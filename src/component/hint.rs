use super::*;

#[derive(Debug)]
pub(crate) struct HintComponent;

impl Component for HintComponent {
  fn render(&self, width: u16) -> Vec<LineComponent> {
    LineComponent::from([
      Span::styled("Type a prompt. Press ", theme::MUTED),
      Span::styled("Ctrl-C", theme::SECONDARY),
      Span::styled(" to quit.", theme::MUTED),
    ])
    .render(width)
  }
}
