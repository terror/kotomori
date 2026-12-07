use super::*;

#[derive(Debug)]
pub(crate) struct TranscriptGroup<'a> {
  pub(crate) component: StackComponent<'a>,
  pub(crate) pending: bool,
  pub(crate) user: bool,
}
