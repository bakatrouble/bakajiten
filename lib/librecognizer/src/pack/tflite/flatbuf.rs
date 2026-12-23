use crate::pack::error::Result;

// Slot numbers below are the generated Python accessors' vtable offsets, not
// schema field indices. Every pointer and extent is checked before indexing.
#[derive(Clone, Copy)]
pub struct Flatbuffer<'a>(pub &'a [u8]);

impl<'a> Flatbuffer<'a> {
    pub fn bytes(self, pos: usize, len: usize) -> Result<&'a [u8]> {
        let end = pos
            .checked_add(len)
            .ok_or_else(|| err!(Format, "byte {pos}: extent overflow ({len} bytes)"))?;
        self.0.get(pos..end).ok_or_else(|| {
            err!(
                Format,
                "byte {pos}: need {len} bytes, file length {}",
                self.0.len()
            )
        })
    }

    pub(super) fn array<const N: usize>(self, pos: usize) -> Result<[u8; N]> {
        let mut out = [0; N];
        out.copy_from_slice(self.bytes(pos, N)?);
        Ok(out)
    }

    fn u16(self, pos: usize) -> Result<u16> {
        Ok(u16::from_le_bytes(self.array(pos)?))
    }
    pub(super) fn u32(self, pos: usize) -> Result<u32> {
        Ok(u32::from_le_bytes(self.array(pos)?))
    }

    pub fn indirect(self, pos: usize) -> Result<usize> {
        let distance = self.u32(pos)? as usize;
        ensure!(
            distance >= 4,
            Format,
            "byte {pos}: invalid relative offset {distance}"
        );
        let target = pos
            .checked_add(distance)
            .ok_or_else(|| err!(Format, "byte {pos}: relative offset overflow"))?;
        self.bytes(target, 4)?;
        Ok(target)
    }

    pub fn table(self, pos: usize) -> Result<Table<'a>> {
        // Shared vtables can be on either side of a table: the offset is signed.
        let distance = self.u32(pos)? as i32;
        let vtable = (pos as i128) - i128::from(distance);
        ensure!(
            vtable >= 0 && vtable <= usize::MAX as i128,
            Format,
            "byte {pos}: invalid vtable offset {distance}"
        );
        let vtable = vtable as usize;
        let vsize = self.u16(vtable)? as usize;
        self.bytes(vtable, 4)?;
        let size = self.u16(vtable + 2)? as usize;
        ensure!(
            vsize >= 4 && vsize.is_multiple_of(2) && size >= 4,
            Format,
            "byte {vtable}: invalid vtable/table size {vsize}/{size}"
        );
        self.bytes(vtable, vsize)?;
        self.bytes(pos, size)?;
        Ok(Table {
            fb: self,
            pos,
            vtable,
            vsize,
            size,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Table<'a> {
    pub(super) fb: Flatbuffer<'a>,
    pub(super) pos: usize,
    vtable: usize,
    vsize: usize,
    size: usize,
}

impl<'a> Table<'a> {
    pub fn field(self, slot: usize, width: usize) -> Result<Option<usize>> {
        if slot >= self.vsize {
            return Ok(None);
        }
        let offset = self.fb.u16(self.vtable + slot)? as usize;
        if offset == 0 {
            return Ok(None);
        }
        ensure!(
            offset >= 4
                && offset
                    .checked_add(width)
                    .is_some_and(|end| end <= self.size),
            Format,
            "byte {}: field points outside table at byte {}",
            self.vtable + slot,
            self.pos
        );
        Ok(Some(self.pos + offset))
    }

    pub(super) fn u8(self, slot: usize, default: u8) -> Result<u8> {
        self.field(slot, 1)?
            .map_or(Ok(default), |p| Ok(self.fb.bytes(p, 1)?[0]))
    }
    pub(super) fn u32(self, slot: usize, default: u32) -> Result<u32> {
        self.field(slot, 4)?.map_or(Ok(default), |p| self.fb.u32(p))
    }
    pub(super) fn i32(self, slot: usize, default: i32) -> Result<i32> {
        Ok(self.u32(slot, default as u32)? as i32)
    }
    pub(super) fn f32(self, slot: usize, default: f32) -> Result<f32> {
        Ok(f32::from_bits(self.u32(slot, default.to_bits())?))
    }

    pub fn vector(self, slot: usize, width: usize) -> Result<Vector<'a>> {
        let Some(field) = self.field(slot, 4)? else {
            return Ok(Vector {
                fb: self.fb,
                pos: self.pos,
                len: 0,
                width,
            });
        };
        let start = self.fb.indirect(field)?;
        let len = self.fb.u32(start)? as usize;
        let extent = len
            .checked_mul(width)
            .ok_or_else(|| err!(Format, "byte {start}: vector size overflow"))?;
        let pos = start + 4;
        self.fb.bytes(pos, extent)?;
        Ok(Vector {
            fb: self.fb,
            pos,
            len,
            width,
        })
    }

    pub fn string(self, slot: usize) -> Result<&'a [u8]> {
        let vector = self.vector(slot, 1)?;
        if self.field(slot, 4)?.is_some() {
            ensure!(
                self.fb.bytes(vector.pos + vector.len, 1)? == [0],
                Format,
                "byte {}: string lacks terminator",
                vector.pos
            );
        }
        self.fb.bytes(vector.pos, vector.len)
    }
}

#[derive(Clone, Copy)]
pub struct Vector<'a> {
    fb: Flatbuffer<'a>,
    pub(super) pos: usize,
    pub(super) len: usize,
    width: usize,
}

impl<'a> Vector<'a> {
    pub fn element(self, index: usize) -> Result<usize> {
        ensure!(
            index < self.len,
            Format,
            "byte {}: vector index {index} exceeds length {}",
            self.pos,
            self.len
        );
        Ok(self.pos + index * self.width)
    }
    pub(super) fn i32(self, index: usize) -> Result<i32> {
        Ok(self.fb.u32(self.element(index)?)? as i32)
    }
    pub(super) fn table(self, index: usize) -> Result<Table<'a>> {
        self.fb.table(self.fb.indirect(self.element(index)?)?)
    }
}
