//! JLPT levels — the implementation lives in the library
//! (`utils::jlpt`) so its tests run as integration tests; this
//! shim keeps the bin-local import path working.

pub(super) use utils::jlpt::JlptIndex;
