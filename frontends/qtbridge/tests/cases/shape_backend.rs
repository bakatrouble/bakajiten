use bakajiten_qtbridge::search::decode;
use bakajiten_qtbridge::shape_backend::*;

fn theme() -> RowTheme {
    RowTheme {
        dark: true,
        selected: false,
        sel_ink: "#fff".into(),
    }
}

#[test]
fn esc_basics() {
    assert_eq!(esc("a&b<c>d"), "a&amp;b&lt;c&gt;d");
}

#[test]
fn highlight_empty_needle() {
    assert_eq!(highlight_html("たべる", "", &theme()), "たべる");
}

#[test]
fn highlight_hit_wraps() {
    let html = highlight_html("食べる", "食", &theme());
    assert!(html.contains("<font"), "{html}");
    assert!(html.contains("食"), "{html}");
}

#[test]
fn highlight_missing_needle_verbatim() {
    assert_eq!(highlight_html("たべる", "zz", &theme()), "たべる");
}

#[test]
fn highlight_runs_stay_full_size() {
    // Main-text highlight never shrinks: only tag runs carry
    // the small step.
    let html = highlight_html("食べる", "食", &theme());
    assert!(!html.contains("size="), "{html}");
}

/// Strip `<…>` runs: `esc` only escapes `&<>`, so the
/// remainder is the rendered plain text `positionAt` resolves.
fn strip_tags(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        if c == '<' {
            in_tag = true;
        } else if c == '>' {
            in_tag = false;
        } else if !in_tag {
            out.push(c);
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

#[test]
fn meaning_tags_render_small_with_tip_spans() {
    use bakajiten_qtbridge::search::{SearchMode, search_japanese};
    use dict::gloss::{GLOSS_JMDICT_MAGIC, gloss_view};
    let dir = std::env::var("BAKAJITEN_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("/home/user/dev/japdic/data"));
    if !dir.join("jmdict.bin").is_file() {
        eprintln!("skipped: no packed data");
        return;
    }
    let bytes = std::fs::read(dir.join("jmdict.bin")).unwrap();
    let held = gloss_view(&bytes, GLOSS_JMDICT_MAGIC).unwrap();
    let (view, blob) = (held.index, held.blob);
    let hits = search_japanese(view, blob, "たべる", SearchMode::Exact, 5);
    assert!(!hits.is_empty());
    let entry = decode(view, blob, hits[0].idx).unwrap();
    let (html, spans) = meaning_runs_html(view, &entry, "", &theme());
    // Tag runs shrink; gloss text does not.
    assert!(html.contains("size=\"-1\""), "{html}");
    assert!(!spans.is_empty(), "tag tips survive shaping");
    // Every span indexes its label in the rendered plain text
    // with a non-empty tip (what the table tooltips show).
    let plain: Vec<char> = strip_tags(&html).chars().collect();
    for (s, e, tip) in &spans {
        assert!(!tip.is_empty(), "span [{s},{e}) has a tip");
        assert!((*e as usize) <= plain.len(), "span [{s},{e}) in bounds");
        let label: String = plain[(*s as usize)..(*e as usize)].iter().collect();
        assert!(!label.is_empty(), "span [{s},{e}) labels text");
        assert!(
            html.contains(&esc(&label)),
            "span [{s},{e}) labels {label:?}"
        );
    }
}

#[test]
fn shape_row_follows_reading_setting() {
    use bakajiten_qtbridge::search::{SearchMode, search_japanese};
    use bakajiten_qtbridge::settings::Reading;
    use dict::gloss::{GLOSS_JMDICT_MAGIC, gloss_view};
    let dir = std::env::var("BAKAJITEN_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("/home/user/dev/japdic/data"));
    if !dir.join("jmdict.bin").is_file() {
        eprintln!("skipped: no packed data");
        return;
    }
    let bytes = std::fs::read(dir.join("jmdict.bin")).unwrap();
    let held = gloss_view(&bytes, GLOSS_JMDICT_MAGIC).unwrap();
    let (view, blob) = (held.index, held.blob);
    let hits = search_japanese(view, blob, "たべる", SearchMode::Exact, 1);
    assert!(!hits.is_empty());
    let entry = decode(view, blob, hits[0].idx).unwrap();
    let kana = shape_row(
        view,
        &entry,
        "",
        bakajiten_qtbridge::search::SearchMode::Exact,
        "",
        "",
        &Reading::Kana,
        true,
        false,
        "#fff",
    );
    let kana_reading = kana.reading.clone();
    assert!(!kana_reading.is_empty());
    assert!(!kana.tag_spans.is_empty(), "spans ride along");
    let hep = shape_row(
        view,
        &entry,
        "",
        bakajiten_qtbridge::search::SearchMode::Exact,
        "",
        "",
        &Reading::Hepburn,
        true,
        false,
        "#fff",
    );
    let hep_reading = hep.reading.clone();
    assert_eq!(
        hep_reading,
        bakajiten_qtbridge::search::display_reading(&kana_reading, &Reading::Hepburn)
    );
    assert!(
        hep_reading.chars().all(|c| c.is_ascii_alphabetic()),
        "{hep_reading}"
    );
    // Kanji headings pass through; kana-only headings show
    // as packed under every mode.
    let kana_head = kana.heading.clone();
    assert_eq!(kana_head, "食べる");
    assert_eq!(hep.heading.as_str(), kana_head);
}
