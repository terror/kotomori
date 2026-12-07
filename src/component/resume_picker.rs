use super::*;

#[derive(Debug)]
pub(crate) struct ResumePickerComponent<'a> {
  pub(crate) picker: &'a ResumePicker,
}

impl<'a> ResumePickerComponent<'a> {
  fn header(&self) -> StackComponent<'a> {
    StackComponent::default().push(LineComponent::blank()).push(
      StackComponent::default()
        .gap(1)
        .push(HeaderComponent {
          first_draw_duration: None,
        })
        .push(LineComponent::from([
          Span::styled("Search previous sessions. Press ", theme::MUTED),
          Span::styled("Enter", theme::SECONDARY),
          Span::styled(" to resume, ", theme::MUTED),
          Span::styled("Esc", theme::SECONDARY),
          Span::styled(" to cancel.", theme::MUTED),
        ]))
        .push(TextFieldComponent {
          label: LineComponent::styled("Search: ", theme::MUTED),
          value: &self.picker.query,
        }),
    )
  }

  fn list(&self) -> ListComponent<'a, LineComponent> {
    let filtered = self.picker.filtered();

    let selected = self.picker.selection.index(filtered.len());

    let items = if filtered.is_empty() {
      vec![LineComponent::styled("No matching sessions.", theme::MUTED)]
    } else {
      filtered
        .into_iter()
        .enumerate()
        .map(|(index, session)| {
          let (marker, style) = if selected == Some(index) {
            ("> ", theme::ACCENT)
          } else {
            ("  ", theme::SECONDARY)
          };

          LineComponent::from([
            Span::styled(marker, style),
            Span::styled(
              session.title.as_deref().unwrap_or("Untitled session"),
              style,
            ),
            Span::styled("  ", theme::MUTED),
            Span::styled(session.detail(), theme::MUTED),
          ])
        })
        .collect()
    };

    ListComponent {
      items,
      scroll: &self.picker.scroll,
      selected,
    }
  }
}

impl Component for ResumePickerComponent<'_> {
  fn height(&self, width: u16) -> u16 {
    self
      .header()
      .height(width)
      .saturating_add(1)
      .saturating_add(self.list().height(width))
  }

  fn render(&self, area: Rect, buffer: &mut Buffer) {
    let header = self.header();

    let height = header.height(area.width).min(area.height);

    header.render(Rect { height, ..area }, buffer);

    let top = height.saturating_add(1).min(area.height);

    self.list().render(
      Rect::new(area.x, area.y + top, area.width, area.height - top),
      buffer,
    );
  }
}
