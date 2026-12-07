use super::*;

#[derive(Debug)]
pub(crate) struct ViewComponent<'a> {
  pub(crate) first_draw_duration: Option<Duration>,
  pub(crate) screen: &'a mut Screen,
}

impl ViewComponent<'_> {
  pub(crate) fn layout(
    &mut self,
    dimensions: Dimensions,
    reset: bool,
  ) -> Output {
    let padding = PaddingComponent { padding: 2 };

    match self.screen {
      Screen::Quit => Output::Inline {
        clear: false,
        history: Vec::new(),
        live: Vec::new(),
      },
      Screen::Resume(picker) => Output::Inline {
        clear: false,
        history: Vec::new(),
        live: padding.layout(dimensions.width, |width| {
          ResumePickerComponent { picker }.layout(Dimensions {
            width,
            ..dimensions
          })
        }),
      },
      Screen::Session(state) => match &mut **state {
        State {
          pager: Some(pager),
          run,
          session,
          ..
        } => Output::Fullscreen(padding.layout(dimensions.width, |width| {
          PagerComponent {
            pager,
            run: run.as_ref(),
            transcript: &session.transcript,
          }
          .layout(Dimensions {
            width,
            ..dimensions
          })
        })),
        state => {
          let scrollback = state.scrollback.filter(|_| !reset);

          let (history, mut live, committed) = SessionComponent {
            first_draw_duration: self.first_draw_duration,
            state,
          }
          .layout(
            padding.width(dimensions.width),
            scrollback.unwrap_or_default(),
          );

          state.scrollback = Some(committed);

          live.drain(..live.len().saturating_sub(dimensions.height));

          Output::Inline {
            clear: scrollback.is_none(),
            history: padding.pad(dimensions.width, history),
            live: padding.pad(dimensions.width, live),
          }
        }
      },
    }
  }
}
