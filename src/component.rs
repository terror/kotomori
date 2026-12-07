use super::*;

mod approval_prompt;
mod composer;
mod error;
mod footer;
mod gutter;
mod header;
mod hint;
mod line;
mod lines;
mod list;
mod markdown;
mod padding;
mod pager;
mod queued_inputs;
mod resume_picker;
mod session;
mod stack;
mod text_field;
mod tool_invocation;
mod transcript;
mod view;

pub(crate) use {
  approval_prompt::ApprovalPromptComponent, composer::ComposerComponent,
  error::ErrorComponent, footer::FooterComponent, gutter::GutterComponent,
  header::HeaderComponent, hint::HintComponent, line::LineComponent,
  lines::LinesComponent, list::ListComponent, markdown::MarkdownComponent,
  padding::PaddingComponent, pager::PagerComponent,
  queued_inputs::QueuedInputsComponent, resume_picker::ResumePickerComponent,
  session::SessionComponent, stack::StackComponent,
  text_field::TextFieldComponent, tool_invocation::ToolInvocationComponent,
  transcript::TranscriptComponent, view::ViewComponent,
};

pub(crate) trait Component: Debug {
  fn fill(&self, dimensions: Dimensions) -> Vec<LineComponent> {
    let area = Rect::new(
      0,
      0,
      dimensions.width,
      u16::try_from(dimensions.height).unwrap_or(u16::MAX),
    );

    let mut buffer = Buffer::empty(area);

    self.render(area, &mut buffer);

    LineComponent::rows(&buffer)
  }

  fn gutter(self, gutter: impl Into<LineComponent>) -> GutterComponent<Self>
  where
    Self: Sized,
  {
    GutterComponent {
      component: self,
      gutter: gutter.into(),
    }
  }

  fn height(&self, width: u16) -> u16;

  fn lines(&self, width: u16) -> Vec<LineComponent> {
    self.fill(Dimensions {
      height: usize::from(self.height(width)),
      width,
    })
  }

  fn padding(self, padding: u16) -> PaddingComponent<Self>
  where
    Self: Sized,
  {
    PaddingComponent {
      component: self,
      padding,
    }
  }

  fn render(&self, area: Rect, buffer: &mut Buffer);
}

pub(crate) trait View: Debug {
  fn view(&self, width: u16) -> impl Component + '_;
}

impl<C: Component> Component for Option<C> {
  fn height(&self, width: u16) -> u16 {
    self.as_ref().map_or(0, |component| component.height(width))
  }

  fn render(&self, area: Rect, buffer: &mut Buffer) {
    if let Some(component) = self {
      component.render(area, buffer);
    }
  }
}

impl<T: View> Component for T {
  fn height(&self, width: u16) -> u16 {
    self.view(width).height(width)
  }

  fn render(&self, area: Rect, buffer: &mut Buffer) {
    self.view(area.width).render(area, buffer);
  }
}
