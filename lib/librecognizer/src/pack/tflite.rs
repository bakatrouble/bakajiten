//! Read ML Kit's handwriting nets straight out of the TFLite flatbuffer.
//!
//! There is no interpreter here and no TFLite dependency: the nets use a custom
//! `bidirectional_sequence_indylstm` op that stock LiteRT does not implement
//! anyway, so we read the weight tensors and evaluate them ourselves.
//!
//! The quantization detail that cost the most to establish: hybrid tensors
//! declared `UINT8` with `zero_point == 0` hold *signed int8 bit patterns*.
//! Neither `v * scale` nor `(v - 128) * scale` is correct; the bytes must be
//! reinterpreted as `i8` first.
//!

use std::vec::Vec;

use crate::pack::error::Result;

mod flatbuf;
mod tensors;

pub use flatbuf::{Flatbuffer, Table, Vector};
use tensors::Tensors;

/// Gate order on axis 0 is always (input, forget, cell, output), taken from
/// operator input slots rather than tensor names.
pub const GATES: usize = 4;

/// One LSTM direction's weights, all dequantized to f32.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectionWeights {
    /// `[GATES][hidden][input]`, flattened row-major.
    pub input_kernels: Vec<f32>,
    /// `[GATES][hidden]` for IndyLSTM's diagonal recurrence, or
    /// `[GATES][hidden][hidden]` for a full one.
    pub recurrent_kernels: Vec<f32>,
    pub diagonal: bool,
    /// `[GATES][hidden]`. Already trained and exported: do not add a separate
    /// forget-bias constant.
    pub biases: Vec<f32>,
    pub initial_activation: Vec<f32>,
    pub initial_cell: Vec<f32>,
    pub hidden: usize,
    pub input: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayerWeights {
    pub forward: DirectionWeights,
    pub backward: DirectionWeights,
    pub cell_clip: f32,
    /// Kept verbatim so the custom-op ABI stays checkable against the oracle.
    pub custom_options: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NetworkWeights {
    pub layers: Vec<LayerWeights>,
    /// `[num_classes][2 * last_hidden]`, flattened row-major.
    pub fc_weights: Vec<f32>,
    pub fc_bias: Vec<f32>,
    pub input_size: usize,
    pub num_classes: usize,
}

/// Extract a stack of bidirectional (Indy)LSTMs followed by one linear head.
///
/// Gesture classifiers (emoji, autodraw, shapes) and newer scribe networks are
/// rejected on purpose: their heads are not per-timestep handwriting logits.
/// Peepholes, projections, CIFG and auxiliary inputs fail loudly.
pub fn load_weights(data: &[u8]) -> Result<NetworkWeights> {
    let fb = Flatbuffer(data);
    ensure!(
        fb.bytes(4, 4)? == b"TFL3",
        Format,
        "byte 4: expected TFL3 identifier"
    );
    let model = fb.table(fb.indirect(0)?)?;
    let graphs = model.vector(8, 4)?;
    ensure!(
        graphs.len == 1,
        Unsupported,
        "expected exactly one subgraph (gesture/scribe nets are unsupported)"
    );
    let graph = graphs.table(0)?;
    let graph_inputs = graph.vector(6, 4)?;
    let graph_outputs = graph.vector(8, 4)?;
    ensure!(
        graph_inputs.len == 1 && graph_outputs.len == 1,
        Unsupported,
        "expected one handwriting input and output (gesture/scribe nets are unsupported)"
    );
    let tensors = Tensors {
        tensors: graph.vector(4, 4)?,
        buffers: model.vector(12, 4)?,
    };
    let mut current = graph_inputs.i32(0)?;
    ensure!(
        tensors.shape(current)? == [1, 1, 10],
        Unsupported,
        "expected handwriting input [1, 1, 10] (gesture/scribe nets are unsupported)"
    );
    ensure!(
        tensors.tensor(current)?.u8(6, 0)? == 0,
        Unsupported,
        "only float-input hybrid networks are supported"
    );
    let codes = model.vector(6, 4)?;
    let ops = graph.vector(10, 4)?;
    let mut width = 10;
    let mut layers = Vec::new();
    let mut head = None;
    for k in 0..ops.len {
        let op = ops.table(k)?;
        let code = codes.table(op.u32(4, 0)? as usize)?;
        // The generated accessor falls back to the old int8 field below 127.
        let builtin = code.i32(10, 0)?;
        let builtin = if builtin < 127 {
            i32::from(code.u8(4, 0)? as i8)
        } else {
            builtin
        };
        let custom = code.string(6)?;
        let inputs = op.vector(6, 4)?;
        let outputs = op.vector(8, 4)?;
        ensure!(
            inputs.len > 0 && inputs.i32(0)? == current && outputs.len == 1,
            Format,
            "byte {}: operator {k} is not a connected single-output chain",
            op.pos
        );
        if custom == b"bidirectional_sequence_indylstm" {
            ensure!(
                inputs.len == 29,
                Format,
                "byte {}: expected 29 IndyLSTM inputs",
                op.pos
            );
            let raw = op.vector(14, 1)?;
            let raw_options = fb.bytes(raw.pos, raw.len)?;
            let cell_clip = custom_options(raw_options, raw.pos)?;
            let forward = tensors.direction(inputs, (1, 9, 25), width, true)?;
            let backward = tensors.direction(inputs, (13, 21, 27), width, true)?;
            width = forward
                .hidden
                .checked_add(backward.hidden)
                .ok_or_else(|| err!(Format, "byte {}: output width overflow", op.pos))?;
            layers.push(LayerWeights {
                forward,
                backward,
                cell_clip,
                custom_options: raw_options.to_vec(),
            });
        } else if builtin == 52 {
            ensure!(
                inputs.len == 48,
                Format,
                "byte {}: expected 48 builtin bidirectional LSTM inputs",
                op.pos
            );
            for j in [9, 10, 11, 16, 17, 26, 27, 28, 33, 34]
                .into_iter()
                .chain(39..48)
            {
                ensure!(
                    inputs.i32(j)? == -1,
                    Unsupported,
                    "operator {k}: peepholes, projections and auxiliary LSTM inputs are unsupported"
                );
            }
            for j in [1, 5, 12, 18, 22, 29] {
                ensure!(
                    inputs.i32(j)? >= 0,
                    Unsupported,
                    "operator {k}: CIFG LSTM inputs are unsupported"
                );
            }
            let options = builtin_options(op, 69)?;
            let cell_clip = options.f32(6, 0.0)?;
            ensure!(
                options.u8(4, 0)? == 4
                    && options.u8(10, 0)? != 0
                    && options.f32(8, 0.0)? == 0.0
                    && options.u8(14, 0)? == 0
                    && cell_clip.is_finite()
                    && cell_clip >= 0.0,
                Unsupported,
                "operator {k}: unsupported builtin bidirectional LSTM options"
            );
            // Batch size one makes TimeMajor immaterial to our [T, D] API.
            let _time_major = options.u8(12, 1)?;
            let forward = tensors.direction(inputs, (1, 12, 35), width, false)?;
            let backward = tensors.direction(inputs, (18, 29, 37), width, false)?;
            width = forward
                .hidden
                .checked_add(backward.hidden)
                .ok_or_else(|| err!(Format, "byte {}: output width overflow", op.pos))?;
            layers.push(LayerWeights {
                forward,
                backward,
                cell_clip,
                custom_options: Vec::new(),
            });
        } else if builtin == 9 {
            ensure!(
                !layers.is_empty() && k == ops.len - 1 && inputs.len == 3,
                Unsupported,
                "expected exactly one final fully connected layer (gesture/scribe heads are unsupported)"
            );
            let options = builtin_options(op, 8)?;
            ensure!(
                options.u8(4, 0)? == 0 && options.u8(6, 0)? == 0 && options.u8(10, 0)? == 0,
                Unsupported,
                "expected a plain linear fully connected layer"
            );
            let bias_index = inputs.i32(2)?;
            let bias_shape = tensors.shape(bias_index)?;
            ensure!(
                bias_shape.len() == 1 && bias_shape[0] > 0,
                Format,
                "byte {}: expected nonempty fully connected bias vector",
                op.pos
            );
            let num_classes = bias_shape[0];
            let fc_bias = tensors.read(bias_index, &bias_shape, false)?;
            let fc_weights = tensors.read(inputs.i32(1)?, &[num_classes, width], false)?;
            head = Some((fc_weights, fc_bias));
            width = num_classes;
        } else {
            bail!(
                Unsupported,
                "operator {k}: unsupported operator {:?} (builtin {builtin}); gesture/scribe nets are not handwriting sequence nets",
                core::str::from_utf8(custom).unwrap_or("<non-UTF8 custom code>")
            );
        }
        current = outputs.i32(0)?;
        let shape = tensors.shape(current)?;
        ensure!(
            shape.is_empty() || shape.last() == Some(&width),
            Format,
            "byte {}: operator {k} output width does not match weights",
            op.pos
        );
        ensure!(
            tensors.tensor(current)?.u8(6, 0)? == 0,
            Unsupported,
            "operator {k}: expected float output"
        );
    }
    ensure!(
        current == graph_outputs.i32(0)?,
        Format,
        "byte {}: graph output is not the final operator output",
        graph.pos
    );
    let (fc_weights, fc_bias) = head.ok_or_else(|| err!(Unsupported, "network does not end in fully connected handwriting logits; gesture/scribe nets are unsupported"))?;
    Ok(NetworkWeights {
        layers,
        num_classes: fc_bias.len(),
        fc_weights,
        fc_bias,
        input_size: 10,
    })
}

pub fn custom_options(data: &[u8], offset: usize) -> Result<f32> {
    ensure!(
        data.len() == 8 && data[4..7] == [4, 1, 1],
        Format,
        "byte {offset}: unsupported IndyLSTM custom options {data:?}"
    );
    // Kannada has 0x02 in byte 7: padding is not a fourth option.
    let clip = f32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    ensure!(
        clip.is_finite() && clip >= 0.0,
        Format,
        "byte {offset}: invalid cell clipping threshold {clip}"
    );
    Ok(clip)
}

pub fn dequantize(
    data: &[u8],
    tensor_type: u8,
    scale: f32,
    zero_point: i64,
    offset: usize,
) -> Result<Vec<f32>> {
    ensure!(
        scale.is_finite() && scale > 0.0,
        Format,
        "byte {offset}: invalid quantization scale {scale}"
    );
    Ok(data
        .iter()
        .map(|&byte| {
            // Historical hybrid UINT8 is signed storage, not an affine shift by 128.
            let value = if tensor_type == 9 || zero_point == 0 {
                (byte as i8) as f32
            } else {
                byte as f32
            };
            (value - zero_point as f32) * scale
        })
        .collect())
}

fn builtin_options(op: Table<'_>, expected: u8) -> Result<Table<'_>> {
    ensure!(
        op.u8(10, 0)? == expected,
        Unsupported,
        "byte {}: missing or unsupported builtin options (expected {expected})",
        op.pos
    );
    let field = op
        .field(12, 4)?
        .ok_or_else(|| err!(Format, "byte {}: missing builtin options table", op.pos))?;
    op.fb.table(op.fb.indirect(field)?)
}
