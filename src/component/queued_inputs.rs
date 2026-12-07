use super::*;

#[derive(Debug)]
pub(crate) struct QueuedInputsComponent<'a> {
  pub(crate) inputs: &'a VecDeque<String>,
}

impl Component for QueuedInputsComponent<'_> {
  fn render(&self, width: u16) -> Vec<LineComponent> {
    StackComponent::default()
      .gap(1)
      .extend(self.inputs.iter().map(|input| {
        StackComponent::default()
          .push(LineComponent::from([Span::styled("Queued", theme::MUTED)]))
          .push(
            LinesComponent::raw(input.split('\n'))
              .gutter(Span::styled("│ ", theme::ACCENT)),
          )
      }))
      .render(width)
  }
}
