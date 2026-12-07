use super::*;

#[derive(Debug)]
pub(crate) enum Output {
  Fullscreen(Vec<LineComponent>),
  Inline {
    history: Vec<LineComponent>,
    live: Vec<LineComponent>,
  },
}
