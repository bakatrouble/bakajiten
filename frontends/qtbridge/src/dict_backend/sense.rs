//! One shaped sense as a QObject.

use qtbridge::qobject;

/// One shaped sense as a QObject.
#[derive(Default)]
pub struct Sense {
    n: i32,
    glosses: String,
    runs: Vec<std::rc::Rc<std::cell::RefCell<super::run::Run>>>,
}

#[qobject]
impl Sense {
    qproperty!("n", Member = n, Notify = n_changed);
    qproperty!("glosses", Member = glosses, Notify = glosses_changed);
    qproperty!("runs", Member = runs, Notify = runs_changed);

    #[qsignal]
    fn n_changed(&mut self);
    #[qsignal]
    fn glosses_changed(&mut self);
    #[qsignal]
    fn runs_changed(&mut self);

    pub fn new(
        n: i32,
        glosses: String,
        runs: Vec<std::rc::Rc<std::cell::RefCell<super::run::Run>>>,
    ) -> Self {
        Self { n, glosses, runs }
    }
    pub fn n(&self) -> i32 {
        self.n
    }
    pub fn plain_text(&self) -> String {
        self.runs
            .iter()
            .map(|r| r.borrow().text().to_string())
            .collect()
    }
}
