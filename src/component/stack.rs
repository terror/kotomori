use super::*;

#[derive(Debug, Default)]
#[must_use]
pub(crate) struct StackComponent<'a> {
  children: Vec<Box<dyn Component + 'a>>,
  gap: u16,
}

impl<'a> StackComponent<'a> {
  pub(crate) fn extend(
    self,
    components: impl IntoIterator<Item = impl Component + 'a>,
  ) -> Self {
    components.into_iter().fold(self, Self::push)
  }

  pub(crate) fn gap(mut self, gap: u16) -> Self {
    self.gap = gap;

    self
  }

  pub(crate) fn push(mut self, component: impl Component + 'a) -> Self {
    self.children.push(Box::new(component));

    self
  }
}

impl Component for StackComponent<'_> {
  fn height(&self, width: u16) -> u16 {
    self
      .children
      .iter()
      .map(|child| child.height(width))
      .filter(|height| *height > 0)
      .fold(None, |total: Option<u16>, height| {
        Some(total.map_or(height, |total| {
          total.saturating_add(self.gap).saturating_add(height)
        }))
      })
      .unwrap_or_default()
  }

  fn render(&self, area: Rect, buffer: &mut Buffer) {
    self
      .children
      .iter()
      .fold(None, |bottom: Option<u16>, child| {
        let height = child.height(area.width);

        if height == 0 {
          return bottom;
        }

        let y = bottom.map_or(area.y, |bottom| bottom.saturating_add(self.gap));

        child.render(
          Rect::new(area.x, y, area.width, height).intersection(area),
          buffer,
        );

        Some(y.saturating_add(height))
      });
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn nested_stacks() {
    let stack = StackComponent::default()
      .push(LineComponent::blank())
      .push(
        StackComponent::default()
          .gap(1)
          .push(
            StackComponent::default()
              .gap(1)
              .push(LineComponent::raw("foo"))
              .push(LineComponent::raw("bar")),
          )
          .push(StackComponent::default())
          .push(
            StackComponent::default()
              .push(LineComponent::raw("baz"))
              .push(LineComponent::raw("qux")),
          ),
      )
      .push(LineComponent::blank());

    assert_eq!(
      stack.lines(80),
      [
        LineComponent::blank(),
        LineComponent::raw("foo"),
        LineComponent::blank(),
        LineComponent::raw("bar"),
        LineComponent::blank(),
        LineComponent::raw("baz"),
        LineComponent::raw("qux"),
        LineComponent::blank(),
      ],
    );
  }

  #[test]
  fn spacing() {
    #[track_caller]
    fn case(gap: u16, children: &[&[&str]], expected: &[&str]) {
      let stack = children
        .iter()
        .fold(StackComponent::default().gap(gap), |stack, child| {
          stack.push(LinesComponent::raw(child.iter().copied()))
        });

      assert_eq!(
        stack.lines(80),
        expected
          .iter()
          .map(|line| LineComponent::raw(*line))
          .collect::<Vec<_>>(),
      );
    }

    case(1, &[], &[]);
    case(1, &[&[], &[]], &[]);
    case(1, &[&[], &["foo"], &[]], &["foo"]);
    case(0, &[&["foo"], &["bar"]], &["foo", "bar"]);
    case(1, &[&["foo"], &[], &["bar"]], &["foo", "", "bar"]);
    case(2, &[&["foo"], &["bar"]], &["foo", "", "", "bar"]);
    case(
      1,
      &[&["", "foo", "", "", "bar", ""]],
      &["", "foo", "", "", "bar", ""],
    );
    case(
      1,
      &[&["foo", ""], &["", "bar"]],
      &["foo", "", "", "", "bar"],
    );
    case(1, &[&[""], &["foo"], &[""]], &["", "", "foo", "", ""]);
  }
}
