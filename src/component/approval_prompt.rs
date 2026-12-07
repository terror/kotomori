use super::*;

#[derive(Debug)]
pub(crate) struct ApprovalPromptComponent<'a> {
  pub(crate) request: &'a ApprovalRequest,
}

impl Component for ApprovalPromptComponent<'_> {
  fn render(&self, width: u16) -> Vec<LineComponent> {
    LinesComponent {
      lines: vec![
        LineComponent::from([
          Span::styled("?", theme::ACCENT),
          Span::raw(" Approve "),
          Span::raw(self.request.invocation.to_string()),
          Span::raw("?"),
        ]),
        LineComponent::from([
          Span::styled("y", theme::SUCCESS),
          Span::styled(" approve · ", theme::MUTED),
          Span::styled("n/Esc", theme::DANGER),
          Span::styled(" deny", theme::MUTED),
        ]),
      ],
    }
    .render(width)
  }
}
