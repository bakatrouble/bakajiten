use std::vec::Vec;

use super::{DirectionWeights, GATES, Table, Vector, dequantize};
use crate::pack::error::Result;

pub(super) struct Tensors<'a> {
    pub(super) tensors: Vector<'a>,
    pub(super) buffers: Vector<'a>,
}

impl Tensors<'_> {
    pub(super) fn tensor(&self, index: i32) -> Result<Table<'_>> {
        ensure!(
            index >= 0,
            Format,
            "byte {}: missing or invalid tensor index {index}",
            self.tensors.pos
        );
        self.tensors.table(index as usize)
    }

    pub(super) fn shape(&self, index: i32) -> Result<Vec<usize>> {
        let shape = self.tensor(index)?.vector(4, 4)?;
        (0..shape.len)
            .map(|i| {
                let dim = shape.i32(i)?;
                ensure!(
                    dim >= 0,
                    Format,
                    "byte {}: negative tensor {index} dimension {dim}",
                    shape.pos + i * 4
                );
                Ok(dim as usize)
            })
            .collect()
    }

    pub(super) fn read(&self, index: i32, expected: &[usize], state: bool) -> Result<Vec<f32>> {
        let tensor = self.tensor(index)?;
        ensure!(
            self.shape(index)? == expected,
            Format,
            "byte {}: tensor {index} shape does not match {expected:?}",
            tensor.pos
        );
        let count = expected
            .iter()
            .try_fold(1usize, |n, &dim| n.checked_mul(dim))
            .ok_or_else(|| err!(Format, "byte {}: tensor shape overflow", tensor.pos))?;
        let kind = tensor.u8(6, 0)?;
        ensure!(
            matches!(kind, 0 | 3 | 9),
            Unsupported,
            "tensor {index}: unsupported weight type {kind}"
        );
        let buffer = self
            .buffers
            .table(tensor.u32(8, 0)? as usize)?
            .vector(4, 1)?;
        if buffer.len == 0 && state && kind == 0 {
            return Ok(vec![0.0; count]);
        }
        let element_size = if kind == 0 { 4 } else { 1 };
        ensure!(
            buffer.len > 0 && count.checked_mul(element_size) == Some(buffer.len),
            Format,
            "byte {}: tensor {index} buffer size does not match {expected:?}",
            buffer.pos
        );
        let bytes = tensor.fb.bytes(buffer.pos, buffer.len)?;
        let values = if kind == 0 {
            bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect()
        } else {
            let field = tensor.field(12, 4)?.ok_or_else(|| {
                err!(
                    Format,
                    "byte {}: tensor {index} has no quantization",
                    tensor.pos
                )
            })?;
            let quant = tensor.fb.table(tensor.fb.indirect(field)?)?;
            let scale = quant.vector(8, 4)?;
            let zero_point = quant.vector(10, 8)?;
            ensure!(
                scale.len == 1 && zero_point.len == 1,
                Format,
                "byte {}: tensor {index} expected per-tensor quantization",
                quant.pos
            );
            dequantize(
                bytes,
                kind,
                f32::from_bits(tensor.fb.u32(scale.pos)?),
                i64::from_le_bytes(tensor.fb.array(zero_point.pos)?),
                scale.pos,
            )?
        };
        ensure!(
            values.iter().all(|x| x.is_finite()),
            Format,
            "byte {}: tensor {index} has nonfinite weights",
            buffer.pos
        );
        Ok(values)
    }

    pub(super) fn direction(
        &self,
        inputs: Vector<'_>,
        slots: (usize, usize, usize),
        width: usize,
        diagonal: bool,
    ) -> Result<DirectionWeights> {
        let (start, bias_start, state_start) = slots;
        let bias_shape = self.shape(inputs.i32(bias_start)?)?;
        ensure!(
            bias_shape.len() == 1 && bias_shape[0] > 0,
            Format,
            "byte {}: expected nonempty gate bias vector",
            inputs.pos
        );
        let hidden = bias_shape[0];
        let mut input_kernels = Vec::new();
        let mut recurrent_kernels = Vec::new();
        let mut biases = Vec::new();
        let rec_shape = if diagonal {
            vec![hidden]
        } else {
            vec![hidden, hidden]
        };
        for gate in 0..GATES {
            input_kernels.extend(self.read(inputs.i32(start + gate)?, &[hidden, width], false)?);
            recurrent_kernels.extend(self.read(
                inputs.i32(start + 4 + gate)?,
                &rec_shape,
                false,
            )?);
            biases.extend(self.read(inputs.i32(bias_start + gate)?, &[hidden], false)?);
        }
        Ok(DirectionWeights {
            input_kernels,
            recurrent_kernels,
            diagonal,
            biases,
            initial_activation: self.read(inputs.i32(state_start)?, &[1, hidden], true)?,
            initial_cell: self.read(inputs.i32(state_start + 1)?, &[1, hidden], true)?,
            hidden,
            input: width,
        })
    }
}
