use super::*;

#[derive(Debug)]
pub(crate) struct GutterComponent<C> {
  pub(crate) component: C,
  pub(crate) gutter: LineComponent,
}

impl<C> GutterComponent<C> {
  fn content_width(&self, width: u16) -> u16 {
    width.saturating_sub(u16::try_from(self.gutter.width()).unwrap_or(u16::MAX))
  }
}

impl<C: Component> Component for GutterComponent<C> {
  fn height(&self, width: u16) -> u16 {
    self.component.height(self.content_width(width))
  }

  fn render(&self, area: Rect, buffer: &mut Buffer) {
    let content_width = self.content_width(area.width);

    let height = self.height(area.width).min(area.height);

    let gutter = self.gutter.clip_end(area.width);

    for y in area.top()..area.top() + height {
      Component::render(&gutter, Rect::new(area.x, y, area.width, 1), buffer);
    }

    self.component.render(
      Rect::new(area.right() - content_width, area.y, content_width, height),
      buffer,
    );
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn clips_gutter_when_content_cannot_fit() {
    #[track_caller]
    fn case(input: &str, width: u16, gutter: &str) {
      assert_eq!(
        LineComponent::raw("foo")
          .gutter(Span::styled(input, theme::MUTED))
          .lines(width),
        [LineComponent::styled(gutter, theme::MUTED)],
      );
    }

    case("  │ ", 0, "");
    case("  │ ", 1, " ");
    case("  │ ", 2, "  ");
    case("  │ ", 3, "  │");
    case("  │ ", 4, "  │ ");
    case("#\u{fe0f}", 1, "");
    case("👩‍💻", 1, "");
    case("界", 1, "");
  }

  #[test]
  fn wraps_lines_with_a_styled_gutter() {
    assert_eq!(
      LinesComponent::raw(["foobar"])
        .gutter(
          LineComponent::styled("│", theme::ACCENT)
            .append(Span::styled(" ", theme::MUTED)),
        )
        .lines(5),
      [
        LineComponent::from([
          Span::styled("│", theme::ACCENT),
          Span::styled(" ", theme::MUTED),
          Span::raw("foo"),
        ]),
        LineComponent::from([
          Span::styled("│", theme::ACCENT),
          Span::styled(" ", theme::MUTED),
          Span::raw("bar"),
        ]),
      ]
    );
  }
}
