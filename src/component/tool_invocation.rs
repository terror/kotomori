use super::*;

#[derive(Debug)]
pub(crate) struct ToolInvocationComponent<'a> {
  pub(crate) invocation: ToolInvocation,
  pub(crate) result: Option<&'a ToolResult>,
}

impl ToolInvocationComponent<'_> {
  const OUTPUT_LIMIT: usize = 3;
}

impl Component for ToolInvocationComponent<'_> {
  fn render(&self, width: u16) -> Vec<LineComponent> {
    let (symbol, symbol_style, tense) = match self.result {
      Some(result) if result.outcome == ToolOutcome::Failure => {
        ("●", theme::DANGER, ToolActionTense::Failed)
      }
      Some(_) => ("●", theme::SUCCESS, ToolActionTense::Completed),
      None => ("●", theme::ACCENT, ToolActionTense::Progressive),
    };

    let gutter = LineComponent::styled("  │ ", theme::MUTED);

    let output_width =
      width.saturating_sub(u16::try_from(gutter.width()).unwrap_or(u16::MAX));

    let mut details = self.invocation.kind.details();

    let exit_status = self.result.and_then(|result| result.exit_status);

    if matches!(exit_status, Some(status) if status != 0) {
      details.push(("exit", exit_status.unwrap().to_string()));
    }

    StackComponent::default()
      .push(LineComponent::from([
        Span::styled(symbol, symbol_style),
        Span::raw(" "),
        Span::raw(self.invocation.title(tense)),
      ]))
      .extend(details.into_iter().map(|(label, value)| {
        LineComponent::from([
          Span::styled(format!("{label} "), theme::MUTED),
          Span::raw(value),
        ])
        .gutter(gutter.clone())
      }))
      .push(self.result.and_then(ToolResult::output).map(|output| {
        let output = output
          .lines()
          .filter(|line| !line.is_empty())
          .collect::<Vec<_>>();

        let mut lines = output
          .iter()
          .take(Self::OUTPUT_LIMIT)
          .map(|line| LineComponent::raw(*line).ellipsize(output_width))
          .collect::<Vec<_>>();

        let omitted = output.len().saturating_sub(Self::OUTPUT_LIMIT);

        if omitted > 0 {
          lines.push(LineComponent::from([Span::styled(
            format!(
              "... {omitted} more {}",
              if omitted == 1 { "line" } else { "lines" }
            ),
            theme::MUTED,
          )]));
        }

        LinesComponent { lines }.gutter(gutter)
      }))
      .render(width)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn renders_limited_non_empty_lines() {
    #[track_caller]
    fn case(output: &str, expected: &[LineComponent]) {
      let invocation = ToolInvocation::new(
        "foo",
        ToolInvocationKind::Command(CommandTool {
          command: "bar".into(),
          cwd: None,
          timeout_seconds: None,
        }),
      );

      let result = ToolResult {
        outcome: ToolOutcome::Success,
        stdout: Some(output.into()),
        ..Default::default()
      };

      assert_eq!(
        ToolInvocationComponent {
          invocation,
          result: Some(&result)
        }
        .render(9),
        once(LineComponent::from([
          Span::styled("●", theme::SUCCESS),
          Span::raw(" Ran bar"),
        ]))
        .chain(expected.iter().cloned().map(|line| {
          LineComponent::styled("  │ ", theme::MUTED).append(line)
        }))
        .collect::<Vec<_>>(),
      );
    }

    case(
      "\n👩‍💻foobar\n\nbar\nbaz\nfoo\nbar\nbaz\n",
      &[
        LineComponent::raw("👩‍💻..."),
        LineComponent::raw("bar"),
        LineComponent::raw("baz"),
        LineComponent::from([Span::styled("... 3", theme::MUTED)]),
        LineComponent::from([Span::styled(" more", theme::MUTED)]),
        LineComponent::from([Span::styled(" line", theme::MUTED)]),
        LineComponent::from([Span::styled("s", theme::MUTED)]),
      ],
    );

    case(
      "\n👩‍💻foobar\n\nbar\nbaz\nfoo\n",
      &[
        LineComponent::raw("👩‍💻..."),
        LineComponent::raw("bar"),
        LineComponent::raw("baz"),
        LineComponent::from([Span::styled("... 1", theme::MUTED)]),
        LineComponent::from([Span::styled(" more", theme::MUTED)]),
        LineComponent::from([Span::styled(" line", theme::MUTED)]),
      ],
    );

    case(
      "\n👩‍💻foobar\n\nbar\nbaz\n",
      &[
        LineComponent::raw("👩‍💻..."),
        LineComponent::raw("bar"),
        LineComponent::raw("baz"),
      ],
    );
  }

  #[test]
  fn wraps_details_inside_gutter() {
    let invocation = ToolInvocation::new(
      "foo",
      ToolInvocationKind::Command(CommandTool {
        command: "bar".into(),
        cwd: Some("foobar".into()),
        timeout_seconds: None,
      }),
    );

    let result = ToolResult {
      outcome: ToolOutcome::Success,
      ..Default::default()
    };

    assert_eq!(
      ToolInvocationComponent {
        invocation,
        result: Some(&result)
      }
      .render(10),
      [
        LineComponent::from([
          Span::styled("●", theme::SUCCESS),
          Span::raw(" "),
          Span::raw("Ran bar"),
        ]),
        LineComponent::from([
          Span::styled("  │ ", theme::MUTED),
          Span::styled("cwd ", theme::MUTED),
          Span::raw("fo"),
        ]),
        LineComponent::from([
          Span::styled("  │ ", theme::MUTED),
          Span::raw("obar"),
        ]),
      ],
    );
  }
}
