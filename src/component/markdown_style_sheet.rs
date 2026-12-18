use super::*;

#[derive(Clone)]
pub(crate) struct MarkdownStyleSheet;

impl tui_markdown::StyleSheet for MarkdownStyleSheet {
  fn code(&self) -> ratatui_core::style::Style {
    ratatui_core::style::Style::new().fg(ratatui_core::style::Color::Cyan)
  }

  fn code_block_fence(&self) -> &'static str {
    ""
  }

  fn heading_marker(&self, _level: u8) -> &'static str {
    ""
  }
}
