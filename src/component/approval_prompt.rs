use super::*;

#[derive(Debug)]
pub(crate) struct ApprovalPromptComponent<'a> {
  pub(crate) request: &'a ApprovalRequest,
}

impl View for ApprovalPromptComponent<'_> {
  fn view(&self, _: u16) -> impl Component + '_ {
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
  }
}
