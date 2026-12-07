use super::*;

#[derive(Debug)]
pub(crate) enum Output {
  Fullscreen(Vec<LineComponent>),
  Inline {
    clear: bool,
    history: Vec<LineComponent>,
    live: Vec<LineComponent>,
  },
}
