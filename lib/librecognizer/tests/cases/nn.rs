use std::path::Path;

use recognizer::nn::*;

#[test]
fn rejects_missing_file_and_garbage_bytes() {
    assert!(matches!(
        BiLstm::load(Path::new("/tmp/opencode-no-such-model-xyz.safetensors")),
        Err(NnError::Io(_))
    ));
    assert!(BiLstm::from_bytes(b"not a safetensors file").is_err());
}
