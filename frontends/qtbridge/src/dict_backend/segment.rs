//! One article text segment (global selection map entry).

use qtbridge::qobject;

/// One article text segment (global selection map entry).
#[derive(Default)]
pub struct Segment {
    kind: String,
    n: i32,
    pos: i32,
    start: i32,
    end: i32,
}

#[qobject]
impl Segment {
    qproperty!("kind", Member = kind, Notify = kind_changed);
    qproperty!("n", Member = n, Notify = n_changed);
    qproperty!("pos", Member = pos, Notify = pos_changed);
    qproperty!("start", Member = start, Notify = start_changed);
    qproperty!("end", Member = end, Notify = end_changed);

    #[qsignal]
    fn kind_changed(&mut self);
    #[qsignal]
    fn n_changed(&mut self);
    #[qsignal]
    fn pos_changed(&mut self);
    #[qsignal]
    fn start_changed(&mut self);
    #[qsignal]
    fn end_changed(&mut self);

    pub fn new(kind: String, n: i32, pos: i32, start: i32, end: i32) -> Self {
        Self {
            kind,
            n,
            pos,
            start,
            end,
        }
    }
}
