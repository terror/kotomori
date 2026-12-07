use super::*;

#[derive(Debug)]
pub(crate) struct HintComponent;

impl View for HintComponent {
  fn view(&self, _: u16) -> impl Component + '_ {
    LineComponent::from([
      Span::styled("Type a prompt. Press ", theme::MUTED),
      Span::styled("Ctrl-C", theme::SECONDARY),
      Span::styled(" to quit.", theme::MUTED),
    ])
  }
}
