use super::*;

#[derive(Debug)]
pub(crate) struct SessionComponent<'a> {
  pub(crate) first_draw_duration: Option<Duration>,
  pub(crate) state: &'a State,
}

impl Component for SessionComponent<'_> {
  fn render(&self, width: u16) -> Vec<LineComponent> {
    let state = self.state;

    let stack = StackComponent::default()
      .gap(1)
      .push(HeaderComponent {
        first_draw_duration: self.first_draw_duration,
      })
      .push(HintComponent)
      .push(TranscriptComponent {
        reasoning_expanded: state.reasoning_expanded,
        run: state.run.as_ref(),
        state: &state.session.transcript,
      })
      .push(QueuedInputsComponent {
        inputs: &state.queued_inputs,
      })
      .push(
        state
          .run
          .as_ref()
          .and_then(|run| run.approval.as_ref())
          .map(|request| ApprovalPromptComponent {
            answerable: state.composer.is_empty(),
            request,
          }),
      )
      .push(ComposerComponent {
        composer: &state.composer,
      });

    StackComponent::default()
      .push(LineComponent::blank())
      .push(stack.push(FooterComponent {
        directory: &state.session.settings.directory,
        model: &state.session.settings.model,
      }))
      .render(width)
  }
}
