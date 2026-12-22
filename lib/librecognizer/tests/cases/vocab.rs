use recognizer::vocab::*;

fn tiny() -> Vocab {
    // 3-entry table for the mapping test (bypasses the
    // production length check via struct literal).
    Vocab {
        codepoints: vec![String::from(" "), String::from("!"), String::from("あ")],
    }
}

#[test]
fn mapping() {
    assert_eq!(BLANK, 6759);
    assert_eq!(label_of_class(0), Some(2));
    assert_eq!(label_of_class(6759), None);
    let v = tiny();
    assert_eq!(v.char_of_class(6759), None);
    assert_eq!(v.char_of_class(0), Some(" "));
    assert_eq!(v.char_of_class(1), Some("!"));
    assert_eq!(v.char_of_class(2), Some("あ"));
    assert_eq!(v.num_codepoints(), 3);
}

#[test]
fn rejects_wrong_length() {
    assert!(Vocab::new(vec![String::from("a")]).is_err());
    assert!(Vocab::new(vec![]).is_err());
}
