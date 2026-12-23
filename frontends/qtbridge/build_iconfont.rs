// Generate the bakajiten-icons TTF from src/icons/*.svg at build
// time with webfont-generator (fonte), replacing the previous
// compile-time-embedded SVG data URLs. Glyphs land at
// U+F101.. in sorted filename order (close=F101, dictionary=
// F102, ... undo=F10B); src/icons.rs mirrors that order.
// Included from build.rs.


fn generate_icon_font(manifest: &Path, out_dir: &Path) -> PathBuf {
    let icons_dir = manifest.join("src").join("icons");
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(&icons_dir)
        .unwrap_or_else(|e| panic!("bakajiten-qt: read {}: {e}", icons_dir.display()))
        .flatten()
    {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "svg") {
            files.push(path);
        }
    }
    files.sort();
    for f in &files {
        println!("cargo::rerun-if-changed={}", f.display());
    }
    let options = webfont_generator::GenerateWebfontsOptions {
        dest: out_dir.join("font-gen").to_string_lossy().into_owned(),
        files: files
            .iter()
            .map(|f| f.to_string_lossy().into_owned())
            .collect(),
        font_name: Some("bakajiten-icons".to_owned()),
        types: Some(vec![webfont_generator::FontType::Ttf]),
        ..Default::default()
    };
    let result = webfont_generator::generate_sync(options, None)
        .unwrap_or_else(|e| panic!("bakajiten-qt: icon font generation failed: {e}"));
    let bytes = result
        .ttf_bytes()
        .unwrap_or_else(|| panic!("bakajiten-qt: icon font generation produced no TTF"));
    let out = out_dir.join("bakajiten-icons.ttf");
    if std::fs::read(&out).ok().as_deref() != Some(bytes) {
        std::fs::write(&out, bytes).expect("bakajiten-qt: write icon font");
    }
    out
}
