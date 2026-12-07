use super::*;

#[derive(Debug)]
pub(crate) struct MarkdownComponent<'a> {
  pub(crate) text: &'a str,
}

impl View for MarkdownComponent<'_> {
  fn view(&self, width: u16) -> impl Component + '_ {
    let text = tui_markdown::from_str_with_options(
      self.text,
      &tui_markdown::Options::new(MarkdownStyleSheet).table_width(width),
    );

    LinesComponent {
      lines: text
        .lines
        .into_iter()
        .map(|line| {
          let style = text.style.patch(line.style);

          line
            .spans
            .into_iter()
            .map(|span| Span::styled(span.content, style.patch(span.style)))
            .collect()
        })
        .collect(),
    }
  }
}

#[derive(Clone)]
struct MarkdownStyleSheet;

impl tui_markdown::StyleSheet for MarkdownStyleSheet {
  fn code(&self) -> Style {
    Style::new().fg(Color::Cyan)
  }

  fn code_block_fence(&self) -> &'static str {
    ""
  }

  fn heading_marker(&self, _level: u8) -> &'static str {
    ""
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn escapes_terminal_controls() {
    assert_eq!(
      MarkdownComponent {
        text: "**foo\x1b[2J**"
      }
      .lines(80),
      [LineComponent::from([Span::styled(
        r"foo\u{1b}[2J",
        Style::new().bold(),
      )])],
    );
  }

  #[test]
  fn renders_code_and_headings_without_delimiters() {
    #[track_caller]
    fn case(text: &str, expected: &[&str]) {
      assert_eq!(
        MarkdownComponent { text }
          .lines(80)
          .into_iter()
          .map(|line| Vec::<Span>::from(line)
            .into_iter()
            .map(|span| span.text)
            .collect::<String>())
          .collect::<Vec<_>>(),
        expected,
      );
    }

    case("# foo", &["foo"]);
    case("```\nfoo\n```", &["foo"]);
    case("```\nfoo", &["foo"]);
    case("", &[]);
  }

  #[test]
  fn renders_styles() {
    assert_eq!(
      MarkdownComponent {
        text: "# *foo*\n\n**bar** ~~baz~~ `qux`"
      }
      .lines(80),
      [
        LineComponent::from([Span::styled(
          "foo",
          Style::new().bold().italic().underlined().on_cyan(),
        )]),
        LineComponent::blank(),
        LineComponent::from([
          Span::styled("bar", Style::new().bold()),
          Span::raw(" "),
          Span::styled("baz", Style::new().crossed_out()),
          Span::raw(" "),
          Span::styled("qux", Style::new().cyan()),
        ]),
      ],
    );
  }

  #[test]
  fn renders_tables() {
    #[track_caller]
    fn case(text: &str, width: u16, expected: &[&str]) {
      assert_eq!(
        MarkdownComponent { text }
          .lines(width)
          .into_iter()
          .map(|line| Vec::<Span>::from(line)
            .into_iter()
            .map(|span| span.text)
            .collect::<String>())
          .collect::<Vec<_>>(),
        expected,
      );
    }

    case(
      "| foo | bar | baz |\n| :--- | :---: | ---: |\n| x | y | z |",
      80,
      &[
        "┌─────┬─────┬─────┐",
        "│ foo │ bar │ baz │",
        "├─────┼─────┼─────┤",
        "│ x   │  y  │   z │",
        "└─────┴─────┴─────┘",
      ],
    );

    case(
      "| foo | bar |\n| --- | --- |\n| **foo baz** | qux |",
      15,
      &[
        "┌───────┬─────┐",
        "│ foo   │ bar │",
        "├───────┼─────┤",
        "│ foo   │ qux │",
        "│ baz   │     │",
        "└───────┴─────┘",
      ],
    );

    case(
      "| foo | bar |\n| --- | --- |\n| 界 | 👩‍💻 |",
      13,
      &[
        "┌─────┬─────┐",
        "│ foo │ bar │",
        "├─────┼─────┤",
        "│ 界  │ 👩‍💻  │",
        "└─────┴─────┘",
      ],
    );

    case(
      "| foo |\n| --- |\n| bar |",
      0,
      &["", "", "", "", "", "", "", "", ""],
    );
  }

  #[test]
  fn wraps_styled_text() {
    assert_eq!(
      MarkdownComponent { text: "**foobar**" }.lines(3),
      ["foo", "bar"].map(|text| LineComponent::from([Span::styled(
        text,
        Style::new().bold(),
      )])),
    );
  }
}
