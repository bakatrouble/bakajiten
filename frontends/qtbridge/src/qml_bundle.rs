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
