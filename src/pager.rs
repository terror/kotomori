use super::*;

#[derive(Debug, Default)]
pub(crate) struct Pager {
  pub(crate) offset: Cell<usize>,
}
