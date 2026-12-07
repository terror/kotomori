use super::*;

#[derive(Debug)]
pub(crate) struct QueuedInputsComponent<'a> {
  pub(crate) inputs: &'a VecDeque<String>,
}

impl View for QueuedInputsComponent<'_> {
  fn view(&self, _: u16) -> impl Component + '_ {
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
  }
}
