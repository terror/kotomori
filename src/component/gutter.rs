use super::*;

#[derive(Debug)]
pub(crate) struct GutterComponent<C> {
  pub(crate) component: C,
  pub(crate) gutter: LineComponent,
}

impl<C: Component> Component for GutterComponent<C> {
  fn render(&self, width: u16) -> Vec<LineComponent> {
    let content_width = width
      .saturating_sub(u16::try_from(self.gutter.width()).unwrap_or(u16::MAX));

    let gutter = self.gutter.clip_end(width);

    self
      .component
      .render(content_width)
      .into_iter()
      .map(|line| gutter.clone().append(line))
      .collect()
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
          .render(width),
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
        .render(5),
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
