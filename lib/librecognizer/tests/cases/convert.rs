use recognizer::convert::*;
use recognizer::pack::recospec::RecoSpec;
use recognizer::pack::tflite::{DirectionWeights, LayerWeights, NetworkWeights};

#[test]
fn rejects_garbage_packs() {
    assert!(matches!(
        convert_model(b"not a tflite", b"not a recospec"),
        Err(ConvertError::Tflite(_))
    ));
}

#[test]
fn rejects_empty_packs() {
    // Empty input must fail as invalid, never panic (packs arrive
    // over the network; the FFI boundary never sees a panic).
    assert!(matches!(
        convert_model(b"", b""),
        Err(ConvertError::Tflite(_))
    ));
}

/// Hand-built weights with exactly the expected pack shape: the
/// baseline every rejection case mutates.
fn valid_weights() -> NetworkWeights {
    fn dir(input: usize) -> DirectionWeights {
        DirectionWeights {
            input_kernels: vec![0.0; 4 * EXPECTED_HIDDEN * input],
            recurrent_kernels: vec![0.0; 4 * EXPECTED_HIDDEN * EXPECTED_HIDDEN],
            diagonal: false,
            biases: vec![0.0; 4 * EXPECTED_HIDDEN],
            initial_activation: vec![0.0; EXPECTED_HIDDEN],
            initial_cell: vec![0.0; EXPECTED_HIDDEN],
            hidden: EXPECTED_HIDDEN,
            input,
        }
    }
    NetworkWeights {
        layers: (0..EXPECTED_LAYERS)
            .map(|li| {
                let input = if li == 0 {
                    EXPECTED_INPUT_DIM
                } else {
                    2 * EXPECTED_HIDDEN
                };
                LayerWeights {
                    forward: dir(input),
                    backward: dir(input),
                    cell_clip: EXPECTED_CELL_CLIP,
                    custom_options: vec![],
                }
            })
            .collect(),
        fc_weights: vec![0.0; EXPECTED_CLASSES * 2 * EXPECTED_HIDDEN],
        fc_bias: vec![0.0; EXPECTED_CLASSES],
        input_size: EXPECTED_INPUT_DIM,
        num_classes: EXPECTED_CLASSES,
    }
}

fn assert_rejects_shape(mutate: impl FnOnce(&mut NetworkWeights), want: &str, case: &str) {
    let mut weights = valid_weights();
    mutate(&mut weights);
    match check_weights(&weights) {
        Err(ConvertError::Unexpected(message)) if message.contains(want) => {}
        other => panic!("{case}: expected Unexpected containing {want:?}, got {other:?}"),
    }
}

#[test]
fn check_weights_rejects_shape_surprises() {
    assert!(check_weights(&valid_weights()).is_ok());
    assert_rejects_shape(
        |w| {
            w.layers.pop();
        },
        "expected 5 layers",
        "layer count",
    );
    assert_rejects_shape(
        |w| w.num_classes = 0,
        "expected 6760 classes",
        "class count",
    );
    assert_rejects_shape(
        |w| w.layers[0].forward.diagonal = true,
        "diagonal recurrence",
        "diagonal",
    );
    assert_rejects_shape(
        |w| w.layers[1].backward.hidden = 1,
        "expected 144",
        "hidden",
    );
    assert_rejects_shape(
        |w| w.layers[0].forward.input = 1,
        "expected 10",
        "input width",
    );
    assert_rejects_shape(
        |w| {
            w.layers[0].forward.input_kernels.pop();
        },
        "bad input kernel length",
        "input kernels",
    );
    assert_rejects_shape(
        |w| w.layers[3].backward.recurrent_kernels.truncate(1),
        "bad recurrent kernel length",
        "recurrent kernels",
    );
    assert_rejects_shape(
        |w| w.layers[4].forward.biases.clear(),
        "bad bias length",
        "biases",
    );
    assert_rejects_shape(
        |w| w.layers[2].forward.initial_activation[0] = 1.0,
        "nonzero initial state",
        "initial activation",
    );
    assert_rejects_shape(
        |w| w.layers[2].backward.initial_cell[0] = 1.0,
        "nonzero initial state",
        "initial cell",
    );
    assert_rejects_shape(|w| w.layers[0].cell_clip = 0.0, "cell clip", "cell clip");
    assert_rejects_shape(
        |w| {
            w.fc_weights.pop();
        },
        "bad fully-connected weight length",
        "fc weights",
    );
    assert_rejects_shape(
        |w| w.fc_bias.clear(),
        "bad fully-connected bias length",
        "fc bias",
    );
    assert_rejects_shape(|w| w.input_size = 0, "input size", "input size");
}

#[test]
fn check_spec_rejects_bad_specs() {
    assert!(matches!(
        check_spec(&RecoSpec::default()),
        Err(ConvertError::Unexpected(message)) if message.contains("charset entries")
    ));
    let mut spec = RecoSpec {
        charset: vec![String::from("a"); EXPECTED_CODEPOINTS],
        ..RecoSpec::default()
    };
    assert!(matches!(
        check_spec(&spec),
        Err(ConvertError::Unexpected(message)) if message.contains("no char-class weights")
    ));
    spec.decoder.char_class_weights = vec![(String::from("x"), 1.0)];
    assert!(matches!(
        check_spec(&spec),
        Err(ConvertError::Unexpected(message)) if message.contains("no char-class table")
    ));
    spec.decoder.char_class_table = Some(String::from("x a"));
    assert!(check_spec(&spec).is_ok());
}

/// Minimal bundle with the given header metadata (no packs needed).
fn bundle_with_meta(meta: Option<std::collections::HashMap<String, String>>) -> Vec<u8> {
    let tensors = vec![(
        String::from("t"),
        safetensors::tensor::TensorView::new(safetensors::Dtype::F32, vec![1], &[0u8; 4])
            .expect("test tensor builds"),
    )];
    safetensors::serialize(tensors, &meta).expect("test bundle serializes")
}

#[test]
fn read_vocab_rejects_malformed_bundles() {
    assert!(matches!(read_vocab(b""), Err(ConvertError::Serialize(_))));
    assert!(matches!(
        read_vocab(b"not a safetensors"),
        Err(ConvertError::Serialize(_))
    ));
    assert!(matches!(
        read_vocab(&bundle_with_meta(None)),
        Err(ConvertError::Unexpected(message)) if message.contains("no vocab metadata")
    ));
    for (vocab, want) in [
        (String::from("{oops"), "Serialize"),
        (String::from(r#"{"codepoints": []}"#), "char_classes"),
        (
            String::from(r#"{"codepoints": [], "char_classes": []}"#),
            "precontext_classes",
        ),
        (
            String::from(r#"{"codepoints": [], "char_classes": [], "precontext_classes": 42}"#),
            "precontext_classes",
        ),
    ] {
        let meta = Some(std::collections::HashMap::from([(
            String::from("vocab"),
            vocab,
        )]));
        match read_vocab(&bundle_with_meta(meta)) {
            Err(ConvertError::Serialize(_)) if want == "Serialize" => {}
            Err(ConvertError::Unexpected(message)) if message.contains(want) => {}
            other => panic!("vocab {want}: expected rejection, got {other:?}"),
        }
    }
}
