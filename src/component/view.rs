use super::*;

#[derive(Debug)]
pub(crate) struct ViewComponent<'a> {
  pub(crate) first_draw_duration: Option<Duration>,
  pub(crate) screen: &'a mut Screen,
}

impl ViewComponent<'_> {
  const PADDING: u16 = 2;

  pub(crate) fn layout(
    &mut self,
    dimensions: Dimensions,
    reset: bool,
  ) -> Output {
    match self.screen {
      Screen::Quit => Output::Inline {
        clear: false,
        history: Vec::new(),
        live: Vec::new(),
      },
      Screen::Resume(picker) => Output::Fullscreen(
        ResumePickerComponent { picker }
          .padding(Self::PADDING)
          .fill(dimensions),
      ),
      Screen::Session(state) => match &mut **state {
        State {
          pager: Some(pager),
          run,
          session,
          ..
        } => Output::Fullscreen(
          PagerComponent {
            pager,
            run: run.as_ref(),
            transcript: &session.transcript,
          }
          .padding(Self::PADDING)
          .fill(dimensions),
        ),
        state => {
          let scrollback = state.scrollback.filter(|_| !reset);

          let (history, mut live, committed) = SessionComponent {
            first_draw_duration: self.first_draw_duration,
            padding: Self::PADDING,
            state,
          }
          .layout(dimensions.width, scrollback.unwrap_or_default());

          state.scrollback = Some(committed);

          live.drain(..live.len().saturating_sub(dimensions.height));

          Output::Inline {
            clear: scrollback.is_none(),
            history,
            live,
          }
        }
      },
    }
  }
}
