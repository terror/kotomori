use super::*;

#[derive(Debug)]
pub(crate) struct ViewComponent<'a> {
  pub(crate) first_draw_duration: Option<Duration>,
  pub(crate) screen: &'a mut Screen,
}

impl ViewComponent<'_> {
  pub(crate) fn layout(&mut self, dimensions: Dimensions) -> Output {
    let padding = PaddingComponent { padding: 2 };

    match self.screen {
      Screen::Quit => Output::Inline {
        history: Vec::new(),
        live: Vec::new(),
      },
      Screen::Resume(picker) => Output::Inline {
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
        state => Output::Inline {
          history: Vec::new(),
          live: padding.layout(dimensions.width, |width| {
            SessionComponent {
              first_draw_duration: self.first_draw_duration,
              state,
            }
            .render(width)
          }),
        },
      },
    }
  }
}
