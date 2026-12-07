use super::*;

#[derive(Debug)]
pub(crate) struct LinesComponent {
  pub(crate) lines: Vec<LineComponent>,
}

impl LinesComponent {
  pub(crate) fn raw<'a>(lines: impl IntoIterator<Item = &'a str>) -> Self {
    Self {
      lines: lines.into_iter().map(LineComponent::raw).collect(),
    }
  }
}

impl LinesComponent {
  fn wrap(&self, width: u16) -> impl Iterator<Item = LineComponent> + '_ {
    self.lines.iter().flat_map(move |line| line.wrap(width))
  }
}

impl Component for LinesComponent {
  fn height(&self, width: u16) -> u16 {
    u16::try_from(self.wrap(width).count()).unwrap_or(u16::MAX)
  }

  fn render(&self, area: Rect, buffer: &mut Buffer) {
    for (y, line) in (area.top()..area.bottom()).zip(self.wrap(area.width)) {
      Component::render(&line, Rect::new(area.x, y, area.width, 1), buffer);
    }
  }
}
