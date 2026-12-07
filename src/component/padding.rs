use super::*;

#[derive(Debug)]
pub(crate) struct PaddingComponent<C> {
  pub(crate) component: C,
  pub(crate) padding: u16,
}

impl<C> PaddingComponent<C> {
  fn amount(&self, width: u16) -> u16 {
    self.padding.min(width.saturating_sub(1) / 2)
  }
}

impl<C: Component> Component for PaddingComponent<C> {
  fn height(&self, width: u16) -> u16 {
    self.component.height(width - self.amount(width) * 2)
  }

  fn render(&self, area: Rect, buffer: &mut Buffer) {
    let amount = self.amount(area.width);

    self.component.render(
      Rect::new(
        area.x + amount,
        area.y,
        area.width - amount * 2,
        area.height,
      ),
      buffer,
    );
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn composes_with_gutters_and_spacing() {
    let stack = StackComponent::default()
      .gap(1)
      .push(
        LinesComponent::raw(["foobar", ""])
          .gutter(Span::styled("│ ", theme::ACCENT)),
      )
      .push(LineComponent::raw("baz"));

    assert_eq!(
      stack.padding(2).lines(9),
      [
        LineComponent::from([
          Span::raw("  "),
          Span::styled("│ ", theme::ACCENT),
          Span::raw("foo"),
        ]),
        LineComponent::from([
          Span::raw("  "),
          Span::styled("│ ", theme::ACCENT),
          Span::raw("bar"),
        ]),
        LineComponent::from([
          Span::raw("  "),
          Span::styled("│ ", theme::ACCENT),
          Span::raw(""),
        ]),
        LineComponent::blank(),
        LineComponent::from([Span::raw("  "), Span::raw("baz")]),
      ],
    );
  }

  #[test]
  fn shrinks_padding_to_fit() {
    #[track_caller]
    fn case(width: u16, expected: &[&str]) {
      assert_eq!(
        LineComponent::raw("foo")
          .padding(2)
          .lines(width)
          .into_iter()
          .map(|line| line.to_string())
          .collect::<Vec<_>>(),
        expected,
      );
    }

    case(0, &[""]);
    case(1, &["f", "o", "o"]);
    case(2, &["fo", "o"]);
    case(3, &[" f", " o", " o"]);
    case(4, &[" fo", " o"]);
    case(5, &["  f", "  o", "  o"]);
    case(6, &["  fo", "  o"]);
    case(7, &["  foo"]);
  }
}
