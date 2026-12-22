//! QML resource bundle registration (bakavid pattern): `build.rs`
//! packs `src/qml/**` into `OUT_DIR/bakajiten.rcc` with Qt's `rcc`;
//! this module embeds the blob and registers it with Qt at startup.
//! QML edits re-bake the bundle in the build script instead of
//! re-expanding a proc macro through the bin crate.

/// Register the embedded QML bundle. Call before the QML engine loads;
/// safe (and cheap) to call more than once.
pub fn register() {
    static RCC: &[u8] = include_bytes!(env!("BAKAJITEN_QML_RCC"));
    assert!(
        qtbridge::qresource::register_bytes(RCC),
        "bakajiten-qt: could not register the QML resource bundle"
    );
}

/// Font URL for the embedded CJK face in `Theme.qml`.
///
/// Release builds embed the font in the bundle (empty string: QML
/// falls back to the qrc path). Debug/test builds leave it out of the
/// bundle and load the sidecar file from the source tree instead, so
/// dev binaries stay ~20MB smaller and QML iterations don't re-link
/// the font bytes.
#[cfg(debug_assertions)]
pub fn font_url() -> String {
    format!(
        "file://{}/src/qml/fonts/NotoSansCJK-Regular.ttc",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// Release builds embed the font (see `font_url` docs).
#[cfg(not(debug_assertions))]
pub fn font_url() -> String {
    String::new()
}
