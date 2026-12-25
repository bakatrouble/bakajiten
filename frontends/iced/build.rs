#![allow(clippy::expect_used, clippy::unwrap_used, clippy::indexing_slicing, reason = "build script: panic is the failure mode")]
//! One icon font for the whole app, family `lucide` (what
//! `shadcn_iced_core::font::ICONS` names), built from
//!
//! - every Lucide glyph the code uses (`lucide::NAME` paths found with
//!   `syn`, plus string literals that name an icon in files calling
//!   `from_name`), taken as SVG from `lucide-static-svg` and kept at
//!   their Lucide codepoints (the table in `shadcn_iced_core`), and
//! - every `src/icons/*.svg`, at U+F101.. in sorted file order, with
//!   the `AppIcon` enum generated for them (`genco`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use genco::prelude::*;
use syn::visit::Visit;

const CUSTOM_FIRST: u32 = 0xF101;

/// `lucide::NAME` paths and icon-name string literals in one file.
#[derive(Default)]
struct Used {
    idents: BTreeSet<String>,
    strings: BTreeSet<String>,
    calls_from_name: bool,
}

impl Used {
    fn scan_tokens(&mut self, tokens: proc_macro2::TokenStream) {
        use proc_macro2::TokenTree;
        let trees: Vec<TokenTree> = tokens.into_iter().collect();
        for (i, tree) in trees.iter().enumerate() {
            match tree {
                TokenTree::Group(g) => self.scan_tokens(g.stream()),
                TokenTree::Ident(id) if id == "lucide" => {
                    // `lucide :: NAME`
                    if let (Some(TokenTree::Punct(a)), Some(TokenTree::Punct(b)), Some(TokenTree::Ident(name))) =
                        (trees.get(i + 1), trees.get(i + 2), trees.get(i + 3))
                        && a.as_char() == ':'
                        && b.as_char() == ':'
                    {
                        self.idents.insert(name.to_string());
                    }
                }
                TokenTree::Literal(lit) => {
                    if let Ok(syn::Lit::Str(s)) = syn::parse_str::<syn::Lit>(&lit.to_string()) {
                        self.strings.insert(s.value());
                    }
                }
                _ => {}
            }
        }
    }
}

impl<'ast> Visit<'ast> for Used {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*call.func
            && p.path.segments.last().is_some_and(|s| s.ident == "from_name")
        {
            self.calls_from_name = true;
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_lit_str(&mut self, lit: &'ast syn::LitStr) {
        self.strings.insert(lit.value());
    }

    // Macro bodies (`column![...]`) are opaque tokens: scan them too.
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.scan_tokens(mac.tokens.clone());
        syn::visit::visit_macro(self, mac);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        if let [.., parent, name] = segs.as_slice()
            && parent == "lucide"
        {
            self.idents.insert(name.clone());
        }
        syn::visit::visit_path(self, path);
    }
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// (const ident, kebab name, codepoint) of every Lucide icon.
fn lucide_table(file: &Path) -> Vec<(String, String, char)> {
    let src = std::fs::read_to_string(file).expect("read lucide.rs");
    let parsed = syn::parse_file(&src).expect("parse lucide.rs");
    let mut table = Vec::new();
    for item in parsed.items {
        let syn::Item::Const(c) = item else { continue };
        let doc = c.attrs.iter().find_map(|a| match &a.meta {
            syn::Meta::NameValue(nv) if nv.path.is_ident("doc") => match &nv.value {
                syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => Some(s.value()),
                _ => None,
            },
            _ => None,
        });
        let name = doc.and_then(|d| d.split('`').nth(1).map(str::to_owned));
        let syn::Expr::Call(call) = &*c.expr else { continue };
        let Some(syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Char(ch), .. })) = call.args.first() else { continue };
        if let Some(name) = name {
            table.push((c.ident.to_string(), name, ch.value()));
        }
    }
    table
}

/// Where the `shadcn_iced_core` source lives (asked of cargo).
fn shadcn_dir(manifest: &Path) -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    // Offline first (no network on a warm cache); a clean CI checkout has
    // not downloaded every platform's crates yet, so retry online.
    let run = |offline: bool| {
        let mut cmd = std::process::Command::new(&cargo);
        cmd.args(["metadata", "--format-version", "1"]);
        if offline {
            cmd.arg("--offline");
        }
        cmd.arg("--manifest-path").arg(manifest.join("Cargo.toml")).output().expect("run cargo metadata")
    };
    let mut out = run(true);
    if !out.status.success() {
        out = run(false);
    }
    assert!(out.status.success(), "cargo metadata failed: {}", String::from_utf8_lossy(&out.stderr));
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout).expect("metadata json");
    let pkg = meta["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .find(|p| p["name"] == "shadcn_iced_core")
        .expect("shadcn_iced_core in the dependency graph");
    Path::new(pkg["manifest_path"].as_str().expect("manifest path")).parent().expect("crate dir").to_path_buf()
}

fn write_if_changed(path: &Path, bytes: &[u8]) {
    if std::fs::read(path).ok().as_deref() != Some(bytes) {
        std::fs::write(path, bytes).expect("write generated file");
    }
}

fn pascal(kebab: &str) -> String {
    kebab
        .split(['-', '_'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default()
        })
        .collect()
}

/// Render `src/assets/logo.svg` to 256x256 straight-alpha RGBA for the window icon.
fn window_icon(manifest: &Path, out_dir: &Path) {
    const SIZE: u32 = 256;
    let data = std::fs::read(manifest.join("src/assets/logo.svg")).expect("read logo.svg");
    let tree = resvg::usvg::Tree::from_data(&data, &resvg::usvg::Options::default()).expect("parse logo.svg");
    let mut pixmap = resvg::tiny_skia::Pixmap::new(SIZE, SIZE).expect("logo pixmap");
    let scale = SIZE as f32 / tree.size().width().max(tree.size().height());
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    let rgba: Vec<u8> = pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    write_if_changed(&out_dir.join("logo.rgba"), &rgba);
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("out dir"));
    println!("cargo::rerun-if-changed=src");
    println!("cargo::rerun-if-changed=Cargo.toml");

    window_icon(&manifest, &out_dir);

    // Custom icons: sorted files, codepoints from CUSTOM_FIRST.
    let mut customs: Vec<PathBuf> = std::fs::read_dir(manifest.join("src").join("icons"))
        .expect("read icons dir")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "svg"))
        .collect();
    customs.sort();

    // Lucide glyphs the code uses.
    let shadcn = shadcn_dir(&manifest);
    let table = lucide_table(&shadcn.join("src/icon/lucide.rs"));
    let mut files = Vec::new();
    rust_files(&manifest.join("src"), &mut files);
    rust_files(&shadcn.join("src"), &mut files);
    let (mut idents, mut strings) = (BTreeSet::new(), BTreeSet::new());
    for file in files.iter().filter(|f| !f.ends_with("icon/lucide.rs")) {
        let Ok(src) = std::fs::read_to_string(file) else { continue };
        let parsed = syn::parse_file(&src).unwrap_or_else(|e| panic!("parse {}: {e}", file.display()));
        let mut used = Used::default();
        used.visit_file(&parsed);
        idents.extend(used.idents);
        if used.calls_from_name {
            strings.extend(used.strings);
        }
    }
    let wanted: BTreeMap<&str, (&str, char)> = table
        .iter()
        .filter(|(ident, name, _)| idents.contains(ident) || strings.contains(name))
        .map(|(ident, name, ch)| (ident.as_str(), (name.as_str(), *ch)))
        .collect();
    // Aliases share a codepoint: one glyph each.
    let mut by_char: BTreeMap<char, &str> = BTreeMap::new();
    for (name, ch) in wanted.values() {
        by_char.entry(*ch).or_insert(name);
    }

    // The used Lucide glyphs as SVG files for the font generator.
    let glyph_dir = out_dir.join("glyphs");
    let _ = std::fs::remove_dir_all(&glyph_dir);
    std::fs::create_dir_all(&glyph_dir).expect("glyph dir");
    let catalog: BTreeMap<&str, lucide_static_svg::Icon> =
        lucide_static_svg::Icon::all().iter().map(|icon| (icon.name(), *icon)).collect();
    let mut codepoints: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    let mut paths: Vec<String> = Vec::new();
    for (ch, name) in &by_char {
        // The two Lucide versions may disagree on a name: any alias of the
        // same codepoint will do.
        let (name, icon) = std::iter::once(*name)
            .chain(table.iter().filter(|(_, _, c)| c == ch).map(|(_, n, _)| n.as_str()))
            .find_map(|n| catalog.get(n).map(|icon| (n, icon)))
            .unwrap_or_else(|| panic!("lucide-static-svg has no icon `{name}` (nor an alias)"));
        let glyph = format!("lucide-{name}");
        let file = glyph_dir.join(format!("{glyph}.svg"));
        std::fs::write(&file, icon.svg_str()).expect("write glyph");
        paths.push(file.to_string_lossy().into_owned());
        codepoints.insert(glyph, u32::from(*ch));
    }
    for (i, file) in customs.iter().enumerate() {
        let stem = file.file_stem().and_then(|s| s.to_str()).expect("svg stem").to_owned();
        codepoints.insert(stem, CUSTOM_FIRST + i as u32);
        paths.push(file.to_string_lossy().into_owned());
    }

    let options = webfont_generator::GenerateWebfontsOptions {
        dest: out_dir.join("font-gen").to_string_lossy().into_owned(),
        files: paths,
        // The family `shadcn_iced_core::font::ICONS` asks for.
        font_name: Some("lucide".to_owned()),
        types: Some(vec![webfont_generator::FontType::Ttf]),
        codepoints: Some(codepoints),
        ..Default::default()
    };
    let result = webfont_generator::generate_sync(options, None).expect("icon font generation");
    write_if_changed(&out_dir.join("bakajiten-icons.ttf"), &result.ttf_bytes().expect("icon font TTF"));

    // The enum of the app's own icons.
    let icon = rust::import("shadcn_iced_core::icon", "Icon");
    let variants: Vec<(String, String)> = customs
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let stem = f.file_stem().and_then(|s| s.to_str()).expect("svg stem");
            let ch = char::from_u32(CUSTOM_FIRST + i as u32).expect("codepoint");
            (pascal(stem), format!("'{}'", ch.escape_unicode()))
        })
        .collect();
    let tokens: rust::Tokens = quote! {
        /// The app's own icons (`src/icons/*.svg`), generated by build.rs.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum AppIcon {
            $(for (name, _) in &variants join($['\n']) => $name,)
        }

        impl AppIcon {
            /// The glyph, usable wherever a Lucide icon is.
            pub const fn icon(self) -> $(&icon) {
                match self {
                    $(for (name, ch) in &variants join($['\n']) => Self::$name => $(&icon)::new($ch),)
                }
            }
        }

        impl From<AppIcon> for $(&icon) {
            fn from(icon: AppIcon) -> Self {
                icon.icon()
            }
        }
    };
    let code = tokens.to_file_string().expect("format generated icons");
    write_if_changed(&out_dir.join("app_icons.rs"), code.as_bytes());
}
