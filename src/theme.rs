use super::*;

pub(crate) const ACCENT: Style =
  Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD);

pub(crate) const DANGER: Style =
  Style::new().fg(Color::Red).add_modifier(Modifier::BOLD);

pub(crate) const MUTED: Style = Style::new().fg(Color::DarkGray);

pub(crate) const SECONDARY: Style = Style::new().fg(Color::Gray);

pub(crate) const SELECTION: Style =
  Style::new().add_modifier(Modifier::REVERSED);

pub(crate) const SUCCESS: Style =
  Style::new().fg(Color::Green).add_modifier(Modifier::BOLD);
