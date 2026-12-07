use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Span {
  pub(crate) style: Style,
  pub(crate) text: String,
}

impl Span {
  const TAB_WIDTH: usize = 4;

  fn new(text: impl Into<String>, style: Style) -> Self {
    let text = text.into();

    if !text.chars().any(char::is_control) {
      return Self { style, text };
    }

    let mut escaped = String::with_capacity(text.len());

    let mut width = 0;

    for (index, segment) in text.split('\t').enumerate() {
      if index > 0 {
        let spaces = Self::TAB_WIDTH - width % Self::TAB_WIDTH;

        escaped.push_str(&" ".repeat(spaces));

        width += spaces;
      }

      let start = escaped.len();

      for c in segment.chars() {
        if c.is_control() {
          escaped.extend(c.escape_default());
        } else {
          escaped.push(c);
        }
      }

      width += escaped[start..].width();
    }

    Self {
      style,
      text: escaped,
    }
  }

  pub(crate) fn raw(text: impl Into<String>) -> Self {
    Self::new(text, Style::new())
  }

  pub(crate) fn styled(text: impl Into<String>, style: Style) -> Self {
    Self::new(text, style)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn escapes_terminal_controls_and_preserves_unicode() {
    let input = "foo\x1b[2J\x1b]52;c;Zm9v\x07\r\x08\u{009b}\u{009c}\u{009d}界";

    let expected = concat!(
      r"foo\u{1b}[2J\u{1b}]52;c;Zm9v\u{7}\r\u{8}",
      r"\u{9b}\u{9c}\u{9d}界",
    );

    for span in [Span::raw(input), Span::styled(input, theme::ACCENT)] {
      assert_eq!(span.text, expected);
    }
  }

  #[test]
  fn expands_tabs_to_tab_stops() {
    #[track_caller]
    fn case(input: &str, expected: &str) {
      assert_eq!(Span::raw(input).text, expected);
    }

    case("\tfoo", "    foo");
    case("f\too", "f   oo");
    case("foo\tbar", "foo bar");
    case("foob\tar", "foob    ar");
    case("界\tfoo", "界  foo");
    case("\x07\tfoo", r"\u{7}   foo");
  }
}
