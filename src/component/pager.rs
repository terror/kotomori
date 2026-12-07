use super::*;

#[derive(Debug)]
pub(crate) struct PagerComponent<'a> {
  pub(crate) pager: &'a mut Pager,
  pub(crate) run: Option<&'a Run>,
  pub(crate) transcript: &'a Transcript,
}

impl PagerComponent<'_> {
  pub(crate) fn layout(
    &mut self,
    dimensions: Dimensions,
  ) -> Vec<LineComponent> {
    let rows = TranscriptComponent {
      reasoning_expanded: true,
      run: self.run,
      state: self.transcript,
    }
    .render(dimensions.width);

    let height = dimensions.height.saturating_sub(2);

    self.pager.offset =
      self.pager.offset.min(rows.len().saturating_sub(height));

    let end = rows.len() - self.pager.offset;

    let mut lines = rows
      .into_iter()
      .take(end)
      .skip(end.saturating_sub(height))
      .collect::<Vec<_>>();

    lines.resize_with(height, LineComponent::blank);

    lines.push(LineComponent::blank());

    lines.push(
      LineComponent::from([
        Span::styled("Transcript. Press ", Style::Muted),
        Span::styled("↑/↓", Style::Secondary),
        Span::styled(" to scroll, ", Style::Muted),
        Span::styled("Esc", Style::Secondary),
        Span::styled(" to close.", Style::Muted),
      ])
      .ellipsize(dimensions.width),
    );

    lines
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn scrolls_from_bottom_and_clamps_offset() {
    #[track_caller]
    fn case(offset: usize, expected: &[&str], clamped: usize) {
      let mut pager = Pager { offset };

      let lines = PagerComponent {
        pager: &mut pager,
        run: None,
        transcript: &Transcript::new(vec![TranscriptEntry::Notice(
          "foo\nbar\nbaz".into(),
        )]),
      }
      .layout(Dimensions {
        height: 4,
        width: 80,
      });

      assert_eq!(
        lines[..2],
        expected
          .iter()
          .map(|line| LineComponent::raw(*line))
          .collect::<Vec<_>>(),
      );

      assert_eq!(pager.offset, clamped);
    }

    case(0, &["bar", "baz"], 0);
    case(1, &["foo", "bar"], 1);
    case(5, &["foo", "bar"], 1);
  }
}
