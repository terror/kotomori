use super::*;

#[derive(Debug)]
pub(crate) struct PagerComponent<'a> {
  pub(crate) pager: &'a Pager,
  pub(crate) run: Option<&'a Run>,
  pub(crate) transcript: &'a Transcript,
}

impl PagerComponent<'_> {
  fn transcript(&self) -> TranscriptComponent<'_> {
    TranscriptComponent {
      reasoning_expanded: true,
      run: self.run,
      state: self.transcript,
    }
  }
}

impl Component for PagerComponent<'_> {
  fn height(&self, width: u16) -> u16 {
    self.transcript().height(width).saturating_add(2)
  }

  fn render(&self, area: Rect, buffer: &mut Buffer) {
    let rows = self.transcript().lines(area.width);

    let height = usize::from(area.height.saturating_sub(2));

    let offset = self
      .pager
      .offset
      .get()
      .min(rows.len().saturating_sub(height));

    self.pager.offset.set(offset);

    let end = rows.len() - offset;

    for (y, row) in (area.top()..area.bottom())
      .zip(rows.into_iter().take(end).skip(end.saturating_sub(height)))
    {
      row.render(Rect::new(area.x, y, area.width, 1), buffer);
    }

    if area.height > 0 {
      LineComponent::from([
        Span::styled("Transcript. Press ", theme::MUTED),
        Span::styled("↑/↓", theme::SECONDARY),
        Span::styled(" to scroll, ", theme::MUTED),
        Span::styled("Esc", theme::SECONDARY),
        Span::styled(" to close.", theme::MUTED),
      ])
      .ellipsize(area.width)
      .render(Rect::new(area.x, area.bottom() - 1, area.width, 1), buffer);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn scrolls_from_bottom_and_clamps_offset() {
    #[track_caller]
    fn case(offset: usize, expected: &[&str], clamped: usize) {
      let pager = Pager {
        offset: Cell::new(offset),
      };

      let lines = PagerComponent {
        pager: &pager,
        run: None,
        transcript: &Transcript::new(vec![TranscriptEntry::Notice(
          "foo\nbar\nbaz".into(),
        )]),
      }
      .fill(Dimensions {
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

      assert_eq!(pager.offset.get(), clamped);
    }

    case(0, &["bar", "baz"], 0);
    case(1, &["foo", "bar"], 1);
    case(5, &["foo", "bar"], 1);
  }
}
