use utils::blob::*;
use dict::gloss::record::StrRef;

#[test]
fn exact_duplicates_share_bytes() {
    let mut blob = StrBlob::new();
    let a = blob.intern_key("たなか");
    let b = blob.intern_key("たなか");
    assert_eq!(a, b);
    let (table, bytes) = blob.finish();
    assert_eq!(table.len(), 1);
    assert_eq!(bytes, "たなか".as_bytes());
}

#[test]
fn substrings_reuse_pool_bytes() {
    let mut blob = StrBlob::new();
    blob.intern_key("日本国");
    let id = blob.intern_key("日本");
    // 日本 sits inside 日本国's bytes: no new bytes appended.
    let (table, bytes) = blob.finish();
    assert_eq!(bytes, "日本国".as_bytes());
    assert_eq!(
        table[id as usize],
        StrRef {
            offset: 0,
            len: "日本".len() as u32
        }
    );
    assert_eq!(table.len(), 2);
}

#[test]
fn grams_reuse_key_bytes() {
    let mut blob = StrBlob::new();
    blob.intern_key("にほんご");
    let before = blob.finish().1.len();
    let mut blob = StrBlob::new();
    blob.intern_key("にほんご");
    blob.intern_str("ほんご");
    // The gram sits inside the key bytes: no growth.
    assert_eq!(blob.finish().1.len(), before);
}

#[test]
fn missing_substrings_append() {
    let mut blob = StrBlob::new();
    blob.intern_key("あいう");
    blob.intern_key("えおか");
    let (table, bytes) = blob.finish();
    assert_eq!(table.len(), 2);
    assert_eq!(bytes, "あいうえおか".as_bytes());
}
