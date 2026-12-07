use super::*;

#[derive(Debug)]
pub(crate) struct SessionComponent<'a> {
  pub(crate) first_draw_duration: Option<Duration>,
  pub(crate) padding: u16,
  pub(crate) state: &'a State,
}

impl SessionComponent<'_> {
  pub(crate) fn layout(
    &self,
    width: u16,
    scrollback: usize,
  ) -> (Vec<LineComponent>, Vec<LineComponent>, usize) {
    let state = self.state;

    let transcript = TranscriptComponent {
      reasoning_expanded: false,
      run: state.run.as_ref(),
      state: &state.session.transcript,
    };

    let groups = transcript.groups();

    let pending = groups
      .iter()
      .position(|group| group.pending)
      .unwrap_or(groups.len());

    let stable = if pending == groups.len()
      && groups
        .last()
        .is_some_and(|group| state.run.is_some() || group.user)
    {
      pending - 1
    } else {
      pending
    };

    let committable = if groups.is_empty() { 0 } else { stable + 1 };

    let mut items = once(
      StackComponent::default()
        .gap(1)
        .push(HeaderComponent {
          first_draw_duration: self.first_draw_duration,
        })
        .push(HintComponent),
    )
    .chain(groups.into_iter().map(|group| group.component))
    .collect::<Vec<_>>();

    let committed = scrollback.max(committable).min(items.len());

    let live = items.split_off(committed);

    let history = items
      .into_iter()
      .skip(scrollback)
      .flat_map(|item| {
        let lines = item.padding(self.padding).lines(width);

        if lines.is_empty() {
          lines
        } else {
          once(LineComponent::blank()).chain(lines).collect()
        }
      })
      .collect();

    let mut live = live.into_iter();

    let intro = if committed == 0 { live.next() } else { None };

    let stack = StackComponent::default()
      .gap(1)
      .push(intro)
      .push(
        StackComponent::default()
          .gap(1)
          .extend(live)
          .push(transcript.activity()),
      )
      .push(QueuedInputsComponent {
        inputs: &state.queued_inputs,
      });

    let stack = match state.run.as_ref().and_then(|run| run.approval.as_ref()) {
      Some(request) => stack.push(ApprovalPromptComponent { request }),
      None => stack.push(ComposerComponent {
        composer: &state.composer,
      }),
    };

    let live = StackComponent::default()
      .push(LineComponent::blank())
      .push(stack.push(FooterComponent {
        directory: &state.session.settings.directory,
        model: &state.session.settings.model,
      }))
      .padding(self.padding)
      .lines(width);

    (history, live, committed)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn commits_stable_entries_to_history() {
    #[track_caller]
    fn case(
      entries: Vec<TranscriptEntry>,
      running: bool,
      scrollback: usize,
      expected: (&[&str], &[&str], usize),
    ) {
      let mut state = State::new(Session::new(
        &Settings {
          directory: "foo".into(),
          model: "mock:local".parse().unwrap(),
          prompt: None,
          yolo: false,
        },
        0,
      ));

      state.session.transcript = Transcript::new(entries);

      state.run = running.then(|| Run::new(0));

      let (history, live, committed) = SessionComponent {
        first_draw_duration: None,
        padding: 0,
        state: &state,
      }
      .layout(80, scrollback);

      let text = |lines: Vec<LineComponent>| {
        lines
          .into_iter()
          .map(|line| {
            Vec::<Span>::from(line)
              .into_iter()
              .map(|span| span.text)
              .collect::<String>()
          })
          .collect::<Vec<_>>()
      };

      assert_eq!(text(history), expected.0);
      assert_eq!(text(live), expected.1);
      assert_eq!(committed, expected.2);
    }

    const HEADER: &str =
      concat!(env!("CARGO_PKG_NAME"), "  ", env!("CARGO_PKG_VERSION"));

    const HINT: &str = "Type a prompt. Press Ctrl-C to quit.";

    let user = || {
      TranscriptEntry::Message(Message::User(vec![UserMessageContent::Text(
        "foo".into(),
      )]))
    };

    let agent = || {
      TranscriptEntry::Message(Message::Agent(
        vec![AssistantContent::text("bar")].into(),
      ))
    };

    case(
      Vec::new(),
      false,
      0,
      (
        &[],
        &["", HEADER, "", HINT, "", "│  ", "", "mock · local · foo"],
        0,
      ),
    );

    case(
      vec![user(), agent()],
      false,
      0,
      (
        &["", HEADER, "", HINT, "", "│ foo", "", "bar"],
        &["", "│  ", "", "mock · local · foo"],
        3,
      ),
    );

    case(
      vec![user(), agent()],
      false,
      3,
      (&[], &["", "│  ", "", "mock · local · foo"], 3),
    );

    case(
      vec![user()],
      true,
      0,
      (
        &["", HEADER, "", HINT],
        &[
          "",
          "│ foo",
          "",
          "✦ Working... (0s • Esc to interrupt)",
          "",
          "│  ",
          "",
          "mock · local · foo",
        ],
        1,
      ),
    );
  }
}
