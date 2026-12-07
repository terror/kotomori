use super::*;

#[derive(Debug)]
pub(crate) struct HeaderComponent {
  pub(crate) first_draw_duration: Option<Duration>,
}

impl View for HeaderComponent {
  fn view(&self, _: u16) -> impl Component + '_ {
    let mut spans = vec![
      Span::styled(env!("CARGO_PKG_NAME"), theme::ACCENT),
      Span::raw("  "),
      Span::styled(env!("CARGO_PKG_VERSION"), theme::MUTED),
    ];

    if let Some(duration) = self.first_draw_duration {
      spans.extend([
        Span::styled(" · ", theme::MUTED),
        Span::styled(
          format!("first draw {}ms", duration.as_millis()),
          theme::MUTED,
        ),
      ]);
    }

    LineComponent::from(spans)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rendering_first_draw_duration() {
    assert_eq!(
      HeaderComponent {
        first_draw_duration: Some(Duration::from_millis(42))
      }
      .lines(80),
      [LineComponent::from([
        Span::styled(env!("CARGO_PKG_NAME"), theme::ACCENT),
        Span::raw("  "),
        Span::styled(env!("CARGO_PKG_VERSION"), theme::MUTED),
        Span::styled(" · ", theme::MUTED),
        Span::styled("first draw 42ms", theme::MUTED),
      ])],
    );
  }
}
