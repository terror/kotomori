use super::*;

#[derive(Debug)]
pub(crate) struct Output {
  pub(crate) history: Vec<LineComponent>,
  pub(crate) live: Vec<LineComponent>,
}
