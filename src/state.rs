use super::*;

#[derive(Debug)]
pub(crate) struct State {
  pub(crate) composer: Composer,
  pub(crate) input_idle: Duration,
  pub(crate) next_run_id: u64,
  pub(crate) queued_inputs: VecDeque<String>,
  pub(crate) reasoning_expanded: bool,
  pub(crate) run: Option<Run>,
  pub(crate) session: Session,
  pub(crate) should_quit: bool,
}

impl State {
  const APPROVAL_DELAY: Duration = Duration::from_secs(1);

  pub(crate) fn approval(&self) -> Option<&ApprovalRequest> {
    self
      .run
      .as_ref()?
      .approval
      .as_ref()
      .filter(|_| self.input_idle >= Self::APPROVAL_DELAY)
  }

  fn finish_run(&mut self, entry: Option<TranscriptEntry>) {
    let transcript = &mut self.session.transcript;

    transcript.push_many(self.run.take().and_then(Run::finish));
    transcript.interrupt_pending_calls();
    transcript.push_many(entry);
  }

  fn handle_action(&mut self, action: Action) -> Vec<Effect> {
    if action == Action::Quit && self.run.is_some() {
      return self
        .interrupt_agent()
        .into_iter()
        .chain(self.run_next_queued())
        .collect();
    }

    if self.approval().is_some() {
      self.handle_approval_action(&action);
      return Vec::new();
    }

    self.input_idle = Duration::ZERO;

    match action {
      Action::CompleteCommand => {
        if !self.composer.complete_command() {
          self.composer.input(Input {
            key: Key::Tab,
            ..Default::default()
          });
        }
      }
      Action::Edit(input) => self.composer.input(input),
      Action::Interrupt => {
        let effects = self.interrupt_agent();

        if effects.is_empty() {
          return effects;
        }

        return effects.into_iter().chain(self.run_next_queued()).collect();
      }
      Action::Paste(input) => self.composer.paste(&input),
      Action::Quit => self.quit(),
      Action::SelectNext => self.composer.select_next(),
      Action::SelectPrevious => self.composer.select_previous(),
      Action::Submit | Action::SubmitImmediately => {
        return self.submit(&action);
      }
      Action::ToggleReasoning => {
        self.reasoning_expanded = !self.reasoning_expanded;
      }
    }

    Vec::new()
  }

  fn handle_approval_action(&mut self, action: &Action) {
    match action {
      Action::Edit(Input {
        key: Key::Char(character),
        ctrl: false,
        alt: false,
        ..
      }) => match character.to_ascii_lowercase() {
        'n' => self.resolve_approval(ToolApproval::Denied),
        'y' => self.resolve_approval(ToolApproval::Approved),
        _ => {}
      },
      Action::Interrupt => self.resolve_approval(ToolApproval::Denied),
      Action::ToggleReasoning => {
        self.reasoning_expanded = !self.reasoning_expanded;
      }
      Action::CompleteCommand
      | Action::Edit(_)
      | Action::Paste(_)
      | Action::Quit
      | Action::SelectNext
      | Action::SelectPrevious
      | Action::Submit
      | Action::SubmitImmediately => {}
    }
  }

  fn handle_command(&mut self, command: Command, arguments: &str) -> Vec<Effect> {
    let effects = match command {
      Command::Clear => {
        self.composer.clear_history();
        self.queued_inputs.clear();

        if self.run.is_some() {
          self.finish_run(Some(TranscriptEntry::Interrupted));

          vec![
            Effect::InterruptAgent,
            Effect::SaveSession,
            Effect::NewSession,
          ]
        } else {
          vec![Effect::NewSession]
        }
      }
      Command::Copy => {
        let response = self
          .run
          .as_ref()
          .and_then(|run| run.message.message().text())
          .or_else(|| self.session.transcript.last_response());

        if let Some(response) = response {
          vec![Effect::CopyToClipboard(response)]
        } else {
          self.session.transcript.push(TranscriptEntry::Notice(
            "No assistant response to copy.".into(),
          ));

          Vec::new()
        }
      }
      Command::Fork => {
        if self.session.transcript.messages().is_empty() {
          self
            .session
            .transcript
            .push(TranscriptEntry::Notice("No conversation to fork.".into()));

          Vec::new()
        } else if self.run.is_some() {
          self.finish_run(Some(TranscriptEntry::Interrupted));
          vec![Effect::InterruptAgent, Effect::ForkSession]
        } else {
          vec![Effect::ForkSession]
        }
      }
      Command::Quit => self.handle_action(Action::Quit),
      Command::Rename => {
        if arguments.is_empty() {
          self
            .session
            .transcript
            .push(TranscriptEntry::Notice("Usage: /rename <title>".into()));

          Vec::new()
        } else {
          let title = arguments.split_whitespace().collect::<Vec<_>>().join(" ");

          self
            .session
            .transcript
            .push(TranscriptEntry::Notice(format!(
              "Session renamed to '{title}'."
            )));

          self.session.title = Some(title);

          vec![Effect::SaveSession]
        }
      }
    };

    self.reset_input();

    effects
  }

  pub(crate) fn handle_event(&mut self, event: Event) -> Vec<Effect> {
    match event {
      Event::Action(action) => return self.handle_action(action),
      Event::Agent { event, run_id } => {
        let Some(run) = self.run.as_mut().filter(|run| run.id == run_id) else {
          return Vec::new();
        };

        match event {
          AgentEvent::Done => {
            self.finish_run(None);

            return once(Effect::SaveSession)
              .chain(self.run_next_queued())
              .collect();
          }
          AgentEvent::Update(update) => {
            run.update(update);
          }
          AgentEvent::Message(message) => {
            run.reset_message();

            self
              .session
              .transcript
              .push(TranscriptEntry::Message(message));

            return vec![Effect::SaveSession];
          }
          AgentEvent::Notice(notice) => {
            self
              .session
              .transcript
              .push(TranscriptEntry::Notice(notice));
          }
          AgentEvent::Error(error) => {
            self.finish_run(Some(TranscriptEntry::Error(error)));

            return once(Effect::SaveSession)
              .chain(self.run_next_queued())
              .collect();
          }
          AgentEvent::ToolApprovalRequest(request) => {
            run.approval = Some(request);
          }
        }
      }
      Event::ClipboardCopied(result) => match result {
        Ok(()) => self.session.transcript.push(TranscriptEntry::Notice(
          "Copied last assistant response to clipboard.".into(),
        )),
        Err(error) => self.session.transcript.push(TranscriptEntry::Error(format!(
          "failed to copy response to clipboard: {error}"
        ))),
      },
      Event::Error(error) => {
        let effects = if self.run.is_some() {
          vec![Effect::InterruptAgent]
        } else {
          Vec::new()
        };

        self.finish_run(Some(TranscriptEntry::Error(error)));

        self.should_quit = true;

        return effects
          .into_iter()
          .chain(once(Effect::SaveSession))
          .collect();
      }
      Event::Resize => {}
      Event::SessionForked(result) => match result {
        Ok(session) => {
          self.session = session;

          self
            .session
            .transcript
            .push(TranscriptEntry::Notice("Forked conversation.".into()));

          self.queued_inputs.clear();
        }
        Err(error) => self.session.transcript.push(TranscriptEntry::Error(format!(
          "failed to fork session: {error}"
        ))),
      },
      Event::SessionSaved(result) => match result {
        Ok(saved) => {
          self.session.id = Some(saved.id);
          self.session.title = saved.title;
          self.session.updated_at = saved.updated_at;
        }
        Err(error) => self.session.transcript.push(TranscriptEntry::Error(format!(
          "failed to save session: {error}"
        ))),
      },
      Event::Tick(elapsed) => {
        self.input_idle = self.input_idle.saturating_add(elapsed);

        if let Some(run) = &mut self.run {
          run.tick(elapsed);
        }
      }
    }

    Vec::new()
  }

  fn interrupt_agent(&mut self) -> Vec<Effect> {
    if self.run.is_none() {
      return Vec::new();
    }

    self.finish_run(Some(TranscriptEntry::Interrupted));

    vec![Effect::InterruptAgent, Effect::SaveSession]
  }

  pub(crate) fn new(mut session: Session) -> Self {
    session.transcript.interrupt_pending_calls();

    let history = session
      .transcript
      .entries
      .iter()
      .filter_map(TranscriptEntry::message)
      .filter_map(Message::user_content)
      .map(str::to_owned)
      .collect();

    Self {
      composer: Composer::new(
        session.settings.prompt.as_deref().unwrap_or_default(),
        history,
      ),
      input_idle: Duration::MAX,
      next_run_id: 0,
      queued_inputs: VecDeque::new(),
      reasoning_expanded: false,
      run: None,
      session,
      should_quit: false,
    }
  }

  fn quit(&mut self) {
    self.should_quit = true;
  }

  fn reset_input(&mut self) {
    self.composer.clear();
  }

  fn resolve_approval(&mut self, approval: ToolApproval) {
    if let Some(run) = &mut self.run {
      run.resolve_approval(approval);
    }
  }

  fn run(&mut self, input: String) -> Effect {
    self
      .session
      .transcript
      .push(TranscriptEntry::Message(Message::User(vec![
        UserMessageContent::Text(input),
      ])));

    let messages = self.session.transcript.messages();

    let run_id = self.next_run_id;

    self.next_run_id = self
      .next_run_id
      .checked_add(1)
      .expect("agent run ID overflow");

    self.run = Some(Run::new(run_id));

    Effect::RunAgent { messages, run_id }
  }

  fn run_next_queued(&mut self) -> Vec<Effect> {
    self
      .queued_inputs
      .pop_front()
      .map_or_default(|input| vec![self.run(input)])
  }

  fn submit(&mut self, action: &Action) -> Vec<Effect> {
    let input = self.composer.input_text();
    let trimmed = input.trim();

    if let Some((command, arguments)) = Command::from_input(trimmed).or_else(|| {
      self
        .composer
        .selected_command()
        .map(|command| (command, ""))
    }) {
      return self.handle_command(command, arguments);
    }

    if trimmed.strip_prefix('/').is_some_and(|input| {
      input
        .split(char::is_whitespace)
        .next()
        .is_some_and(|name| !name.contains('/'))
    }) {
      if trimmed.len() > 1 {
        self
          .session
          .transcript
          .push(TranscriptEntry::Notice(format!(
            "Unrecognized command '{trimmed}'. Type \"/\" for a list of supported commands."
          )));
      }

      return Vec::new();
    }

    if trimmed.is_empty() {
      return Vec::new();
    }

    self.composer.remember(&input);
    self.reset_input();

    match action {
      Action::SubmitImmediately if self.run.is_some() => self
        .interrupt_agent()
        .into_iter()
        .chain(once(self.run(input)))
        .collect(),
      _ if self.run.is_some() => {
        self.queued_inputs.push_back(input);
        Vec::new()
      }
      _ => vec![Effect::SaveSession, self.run(input)],
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn agent_events_without_run_are_ignored() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:local".parse().unwrap(),
        prompt: None,
        yolo: false,
      },
      0,
    ));

    let invocation = ToolInvocation::new(
      "foo",
      ToolInvocationKind::Command(CommandTool {
        command: "bar".into(),
        cwd: None,
        timeout_seconds: None,
      }),
    );

    for event in [
      AgentEvent::Message(Message::Agent(
        vec![AssistantContent::ToolCall(invocation.protocol)].into(),
      )),
      AgentEvent::Message(Message::User(vec![UserMessageContent::ToolResult {
        call: CallId::from_wire("foo"),
        name: ToolName::new("command").unwrap(),
        result: ToolResult::default(),
      }])),
      AgentEvent::Done,
    ] {
      assert_eq!(
        state.handle_event(Event::Agent { event, run_id: 0 }),
        Vec::new(),
      );
    }

    assert_eq!(state.run, None);
    assert_eq!(state.session.transcript.entries, []);
  }

  #[test]
  fn agent_notice() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:local".parse().unwrap(),
        prompt: None,
        yolo: false,
      },
      0,
    ));

    state.run = Some(Run::new(0));

    assert_eq!(
      state.handle_event(Event::Agent {
        event: AgentEvent::Notice("bar".into()),
        run_id: 0,
      }),
      [],
    );

    assert_eq!(
      state.session.transcript.entries,
      [TranscriptEntry::Notice("bar".into())]
    );
  }

  #[test]
  fn approval_input() {
    #[track_caller]
    fn case(
      input_idle: Duration,
      action: Action,
      approval: Option<ToolApproval>,
      input: &str,
      expected_idle: Duration,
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

      let (request, mut response_receiver) = ApprovalRequest::new(ToolInvocation::new(
        "foo",
        ToolInvocationKind::Command(CommandTool {
          command: "bar".into(),
          cwd: None,
          timeout_seconds: None,
        }),
      ));

      state.input_idle = input_idle;

      state.run = Some(Run {
        approval: Some(request),
        ..Run::new(0)
      });

      assert_eq!(state.handle_action(action), []);
      assert_eq!(response_receiver.try_recv().ok(), approval);
      assert_eq!(state.composer.input_text(), input);
      assert_eq!(state.input_idle, expected_idle);
    }

    fn edit(character: char, ctrl: bool, alt: bool) -> Action {
      Action::Edit(Input {
        key: Key::Char(character),
        ctrl,
        alt,
        shift: false,
      })
    }

    let shown = Duration::from_secs(1);
    let hidden = Duration::from_millis(999);

    for (action, approval) in [
      (edit('y', false, false), Some(ToolApproval::Approved)),
      (edit('Y', false, false), Some(ToolApproval::Approved)),
      (edit('n', false, false), Some(ToolApproval::Denied)),
      (edit('N', false, false), Some(ToolApproval::Denied)),
      (Action::Interrupt, Some(ToolApproval::Denied)),
      (edit('x', false, false), None),
      (edit('y', true, false), None),
      (edit('n', false, true), None),
      (Action::Paste("foo".into()), None),
    ] {
      case(shown, action, approval, "", shown);
    }

    case(hidden, edit('y', false, false), None, "y", Duration::ZERO);
    case(
      hidden,
      Action::Paste("foo".into()),
      None,
      "foo",
      Duration::ZERO,
    );
  }

  #[test]
  fn approval_shown_after_input_idle() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:local".parse().unwrap(),
        prompt: None,
        yolo: false,
      },
      0,
    ));

    let (request, _response_receiver) = ApprovalRequest::new(ToolInvocation::new(
      "foo",
      ToolInvocationKind::Command(CommandTool {
        command: "bar".into(),
        cwd: None,
        timeout_seconds: None,
      }),
    ));

    state.input_idle = Duration::ZERO;

    state.run = Some(Run {
      approval: Some(request),
      ..Run::new(0)
    });

    state.handle_event(Event::Tick(Duration::from_millis(999)));

    assert!(state.approval().is_none());

    state.handle_event(Event::Tick(Duration::from_millis(1)));

    assert!(state.approval().is_some());
  }

  #[tokio::test]
  async fn approval_terminal_agent_tool_result_drops_pending_request() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:local".parse().unwrap(),
        prompt: Some(String::new()),
        yolo: false,
      },
      0,
    ));

    let (request, response_receiver) = ApprovalRequest::new(ToolInvocation::new(
      "foo",
      ToolInvocationKind::Command(CommandTool {
        command: "bar".into(),
        cwd: None,
        timeout_seconds: None,
      }),
    ));

    state.run = Some(Run {
      approval: Some(request),
      ..Run::new(0)
    });

    state.handle_event(Event::Agent {
      event: AgentEvent::Message(Message::User(vec![UserMessageContent::ToolResult {
        call: CallId::from_wire("foo"),
        name: ToolName::new("command").unwrap(),
        result: ToolResult {
          content: Some("bar".into()),
          ..Default::default()
        },
      }])),
      run_id: 0,
    });

    assert_eq!(state.run, Some(Run::new(0)));
    assert!(response_receiver.await.is_err());
  }

  #[tokio::test]
  async fn approval_terminal_error_drops_pending_request() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:local".parse().unwrap(),
        prompt: None,
        yolo: false,
      },
      0,
    ));

    let (request, response_receiver) = ApprovalRequest::new(ToolInvocation::new(
      "foo",
      ToolInvocationKind::Command(CommandTool {
        command: "bar".into(),
        cwd: None,
        timeout_seconds: None,
      }),
    ));

    state.run = Some(Run {
      approval: Some(request),
      ..Run::new(0)
    });

    state.handle_event(Event::Agent {
      event: AgentEvent::Error("bar".into()),
      run_id: 0,
    });

    assert_eq!(state.run, None);
    assert!(response_receiver.await.is_err());
  }

  #[test]
  #[expect(clippy::too_many_lines)]
  fn completed_messages_survive_resumption() {
    let settings = Settings {
      directory: "foo".into(),
      model: "mock:local".parse().unwrap(),
      prompt: Some("foo".into()),
      yolo: false,
    };

    let mut state = State::new(Session::new(&settings, 0));

    state.handle_event(Event::Action(Action::Submit));

    state.handle_event(Event::Agent {
      event: AgentEvent::Update(MessageUpdate::Text {
        delta: "bar".into(),
        index: 0,
      }),
      run_id: 0,
    });

    state.handle_event(Event::Agent {
      event: AgentEvent::Update(MessageUpdate::ReasoningDelta {
        delta: "baz".into(),
        index: 1,
      }),
      run_id: 0,
    });

    let messages = vec![
      Message::Agent(
        vec![
          AssistantContent::reasoning("foo", "foo"),
          AssistantContent::text("bar"),
          AssistantContent::ToolCall(
            ToolInvocation::new(
              "foo",
              ToolInvocationKind::Command(CommandTool {
                command: "bar".into(),
                cwd: None,
                timeout_seconds: None,
              }),
            )
            .protocol,
          ),
          AssistantContent::text("baz"),
          AssistantContent::ToolCall(
            ToolInvocation::new(
              "bar",
              ToolInvocationKind::Command(CommandTool {
                command: "qux".into(),
                cwd: None,
                timeout_seconds: None,
              }),
            )
            .protocol,
          ),
        ]
        .into(),
      ),
      Message::User(vec![
        UserMessageContent::ToolResult {
          call: CallId::from_wire("bar"),
          name: ToolName::new("command").unwrap(),
          result: ToolResult {
            content: Some("foo".into()),
            ..Default::default()
          },
        },
        UserMessageContent::ToolResult {
          call: CallId::from_wire("foo"),
          name: ToolName::new("command").unwrap(),
          result: ToolResult {
            content: Some("bar".into()),
            ..Default::default()
          },
        },
      ]),
      Message::Agent(vec![AssistantContent::text("qux")].into()),
    ];

    for message in &messages {
      state.handle_event(Event::Agent {
        event: AgentEvent::Message(message.clone()),
        run_id: 0,
      });
    }

    state.handle_event(Event::Agent {
      event: AgentEvent::Done,
      run_id: 0,
    });

    let session = state.session;

    let mut state = State::new(session);

    let messages = once(Message::User(vec![UserMessageContent::Text("foo".into())]))
      .chain(messages)
      .chain(once(Message::User(vec![UserMessageContent::Text(
        "foo".into(),
      )])))
      .collect();

    assert_eq!(
      state.handle_event(Event::Action(Action::Submit)),
      [
        Effect::SaveSession,
        Effect::RunAgent {
          messages,
          run_id: 0
        }
      ]
    );
  }

  #[test]
  fn error_is_not_included_in_next_request() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:local".parse().unwrap(),
        prompt: Some("foo".into()),
        yolo: false,
      },
      0,
    ));

    assert_eq!(
      state.handle_event(Event::Action(Action::Submit)),
      vec![
        Effect::SaveSession,
        Effect::RunAgent {
          messages: vec![Message::User(vec![UserMessageContent::Text("foo".into())])],
          run_id: 0,
        }
      ]
    );

    state.handle_event(Event::Agent {
      event: AgentEvent::Error("bar".into()),
      run_id: 0,
    });

    assert_eq!(
      state.session.transcript.messages(),
      [Message::User(vec![UserMessageContent::Text("foo".into())])]
    );

    for c in "baz".chars() {
      state.handle_event(Event::Action(Action::Edit(Input {
        key: Key::Char(c),
        ..Default::default()
      })));
    }

    assert_eq!(
      state.handle_event(Event::Action(Action::Submit)),
      vec![
        Effect::SaveSession,
        Effect::RunAgent {
          messages: vec![
            Message::User(vec![UserMessageContent::Text("foo".into())]),
            Message::User(vec![UserMessageContent::Text("baz".into())]),
          ],
          run_id: 1,
        }
      ]
    );
  }

  #[test]
  fn failed_save_preserves_run() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:local".parse().unwrap(),
        prompt: None,
        yolo: false,
      },
      0,
    ));

    state.run = Some({
      let mut run = Run::new(0);
      run.update(MessageUpdate::Text {
        delta: "foo".into(),
        index: 0,
      });
      run
    });

    state.session.id = Some(0);

    assert_eq!(
      state.handle_event(Event::SessionSaved(Err("foo".into()))),
      Vec::new()
    );

    assert_eq!(
      state.run,
      Some({
        let mut run = Run::new(0);
        run.update(MessageUpdate::Text {
          delta: "foo".into(),
          index: 0,
        });
        run
      })
    );
    assert_eq!(
      state.session.transcript.entries,
      [TranscriptEntry::Error("failed to save session: foo".into())]
    );
  }

  #[test]
  fn finish_run_saves_partial_output() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:local".parse().unwrap(),
        prompt: None,
        yolo: false,
      },
      0,
    ));

    state.run = Some({
      let mut run = Run::new(0);
      run.update(MessageUpdate::Text {
        delta: "foo".into(),
        index: 0,
      });
      run
    });

    assert_eq!(
      state.handle_event(Event::Agent {
        event: AgentEvent::Done,
        run_id: 0
      }),
      [Effect::SaveSession]
    );

    assert_eq!(state.run, None);
    assert_eq!(
      state.session.transcript.messages(),
      [Message::Agent(vec![AssistantContent::text("foo")].into())]
    );
  }

  #[test]
  fn fork_without_messages() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:local".parse().unwrap(),
        prompt: Some("/fork".into()),
        yolo: false,
      },
      0,
    ));

    state
      .session
      .transcript
      .push(TranscriptEntry::Notice("bar".into()));

    assert_eq!(state.handle_event(Event::Action(Action::Submit)), []);
    assert_eq!(
      state.session.transcript.entries,
      [
        TranscriptEntry::Notice("bar".into()),
        TranscriptEntry::Notice("No conversation to fork.".into()),
      ]
    );
  }

  #[test]
  fn interruption_preserves_streamed_protocol() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:foo".parse().unwrap(),
        prompt: None,
        yolo: false,
      },
      0,
    ));

    state.run = Some(Run::new(0));

    let (event_sender, mut events) = mpsc::unbounded_channel();

    let sink = ProviderSink {
      event_sender,
      run_id: 0,
    };

    let reasoning = Reasoning::new_with_signature("foo", Some("bar".into()))
      .with_id("baz".into())
      .sealed("foo");

    let encrypted = Reasoning::encrypted("qux")
      .with_id("quux".into())
      .sealed("foo");

    for update in [
      MessageUpdate::ReasoningDelta {
        delta: "foo".into(),
        index: 0,
      },
      MessageUpdate::Content {
        index: 0,
        content: AssistantContent::Reasoning(reasoning.clone()),
      },
      MessageUpdate::Content {
        index: 1,
        content: AssistantContent::Reasoning(encrypted.clone()),
      },
      MessageUpdate::Text {
        delta: "quuz".into(),
        index: 2,
      },
    ] {
      sink.update(update).unwrap();
    }

    while let Ok(event) = events.try_recv() {
      state.handle_event(event);
    }

    let content = vec![
      AssistantContent::Reasoning(reasoning),
      AssistantContent::Reasoning(encrypted),
      AssistantContent::text("quuz"),
    ];

    state.handle_event(Event::Action(Action::Interrupt));

    let session = state.session;

    assert_eq!(
      session.transcript.entries,
      [
        TranscriptEntry::Message(Message::Agent(content.into())),
        TranscriptEntry::Interrupted,
      ]
    );
  }

  #[test]
  fn slash_input() {
    #[track_caller]
    fn case(input: &str, effects: &[Effect], entries: &[TranscriptEntry]) {
      let mut state = State::new(Session::new(
        &Settings {
          directory: "foo".into(),
          model: "mock:local".parse().unwrap(),
          prompt: Some(input.into()),
          yolo: false,
        },
        0,
      ));

      assert_eq!(state.handle_event(Event::Action(Action::Submit)), effects);
      assert_eq!(state.session.transcript.entries, entries);
    }

    let message = Message::User(vec![UserMessageContent::Text("/foo/bar baz".into())]);

    case(
      "/foo/bar baz",
      &[
        Effect::SaveSession,
        Effect::RunAgent {
          messages: vec![message.clone()],
          run_id: 0,
        },
      ],
      &[TranscriptEntry::Message(message)],
    );

    case(
      "/foo bar",
      &[],
      &[TranscriptEntry::Notice(
        "Unrecognized command '/foo bar'. Type \"/\" for a list of supported commands.".into(),
      )],
    );
  }

  #[tokio::test]
  async fn stale_agent_events_do_not_mutate_new_run() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:local".parse().unwrap(),
        prompt: Some("old".into()),
        yolo: false,
      },
      0,
    ));

    state.handle_event(Event::Action(Action::Submit));
    state.handle_event(Event::Action(Action::Interrupt));

    for c in "new".chars() {
      state.handle_event(Event::Action(Action::Edit(Input {
        key: Key::Char(c),
        ..Default::default()
      })));
    }

    assert_matches!(
      state.handle_event(Event::Action(Action::Submit)).as_slice(),
      [Effect::SaveSession, Effect::RunAgent { run_id: 1, .. }]
    );

    let invocation = ToolInvocation::new(
      "stale",
      ToolInvocationKind::Command(CommandTool {
        command: "echo".into(),
        cwd: None,
        timeout_seconds: None,
      }),
    );

    let (request, response_receiver) = ApprovalRequest::new(invocation.clone());

    for event in [
      AgentEvent::Update(MessageUpdate::Text {
        delta: "stale".into(),
        index: 0,
      }),
      AgentEvent::Update(MessageUpdate::ReasoningDelta {
        delta: "stale".into(),
        index: 0,
      }),
      AgentEvent::Message(Message::Agent(
        vec![AssistantContent::ToolCall(invocation.protocol)].into(),
      )),
      AgentEvent::Message(Message::User(vec![UserMessageContent::ToolResult {
        call: CallId::from_wire("stale"),
        name: ToolName::new("command").unwrap(),
        result: ToolResult {
          content: Some("stale".into()),
          ..Default::default()
        },
      }])),
      AgentEvent::ToolApprovalRequest(request),
      AgentEvent::Error("stale".into()),
      AgentEvent::Done,
    ] {
      state.handle_event(Event::Agent { event, run_id: 0 });
    }

    assert_eq!(
      response_receiver.await.unwrap_err().to_string(),
      "channel closed"
    );

    assert_eq!(
      state.run.as_ref().and_then(|run| run.approval.as_ref()),
      None
    );

    assert_eq!(state.run, Some(Run::new(1)));

    state.handle_event(Event::Agent {
      event: AgentEvent::Update(MessageUpdate::Text {
        delta: "current".into(),
        index: 0,
      }),
      run_id: 1,
    });

    state.handle_event(Event::Agent {
      event: AgentEvent::Done,
      run_id: 1,
    });

    assert_eq!(
      state.session.transcript.messages(),
      [
        Message::User(vec![UserMessageContent::Text("old".into())]),
        Message::User(vec![UserMessageContent::Text("new".into())]),
        Message::Agent(vec![AssistantContent::text("current")].into()),
      ]
    );
  }

  #[test]
  fn successful_save_updates_metadata_without_saving_again() {
    let settings = Settings {
      directory: "foo".into(),
      model: "mock:foo".parse().unwrap(),
      prompt: None,
      yolo: false,
    };

    let mut state = State::new(Session::new(&settings, 1));

    state
      .session
      .transcript
      .push(TranscriptEntry::Message(Message::User(vec![
        UserMessageContent::Text("bar".into()),
      ])));

    assert_eq!(
      state.handle_event(Event::SessionSaved(Ok(SavedSession {
        id: 2,
        title: Some("bar".into()),
        updated_at: 3,
      }))),
      Vec::new(),
    );
    assert_eq!(
      state.session,
      Session {
        created_at: 1,
        id: Some(2),
        settings,
        title: Some("bar".into()),
        transcript: Transcript::new(vec![TranscriptEntry::Message(Message::User(vec![
          UserMessageContent::Text("bar".into())
        ]),)]),
        updated_at: 3,
      }
    );
    assert_eq!(state.session.settings.directory, "foo");
  }

  #[test]
  fn terminal_error_interrupts_run() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:local".parse().unwrap(),
        prompt: None,
        yolo: false,
      },
      0,
    ));

    state.run = Some(Run::new(0));

    assert_eq!(
      state.handle_event(Event::Error("foo".into())),
      vec![Effect::InterruptAgent, Effect::SaveSession]
    );
    assert_eq!(state.run, None);
    assert_eq!(
      state.session.transcript.entries,
      [TranscriptEntry::Error("foo".into())]
    );
    assert!(state.should_quit);
  }

  #[test]
  fn terminal_error_without_run() {
    let mut state = State::new(Session::new(
      &Settings {
        directory: "foo".into(),
        model: "mock:local".parse().unwrap(),
        prompt: None,
        yolo: false,
      },
      0,
    ));

    assert_eq!(
      state.handle_event(Event::Error("foo".into())),
      vec![Effect::SaveSession]
    );
    assert_eq!(state.run, None);
    assert_eq!(
      state.session.transcript.entries,
      [TranscriptEntry::Error("foo".into())]
    );
    assert!(state.should_quit);
  }

  #[test]
  fn unfinished_reasoning_survives_without_entering_requests() {
    #[track_caller]
    fn case(event: Event, entry: TranscriptEntry) {
      let settings = Settings {
        directory: "foo".into(),
        model: "mock:foo".parse().unwrap(),
        prompt: Some("qux".into()),
        yolo: false,
      };

      let mut state = State::new(Session::new(&settings, 0));

      let reasoning = Reasoning::new_with_signature("foo", Some("bar".into())).sealed("foo");

      let mut run = Run::new(0);

      run.update_many(&[
        MessageUpdate::Content {
          index: 0,
          content: AssistantContent::Reasoning(reasoning.clone()),
        },
        MessageUpdate::Text {
          delta: "baz".into(),
          index: 1,
        },
        MessageUpdate::ReasoningDelta {
          delta: "quux".into(),
          index: 2,
        },
      ]);

      let draft = run.message.clone();

      state.run = Some(run);
      state.handle_event(event);

      let session = state.session;

      assert_eq!(
        session.transcript.entries,
        [TranscriptEntry::Draft(draft), entry]
      );

      let mut state = State::new(session);

      assert_eq!(
        state.handle_event(Event::Action(Action::Submit)),
        [
          Effect::SaveSession,
          Effect::RunAgent {
            messages: vec![
              Message::Agent(
                vec![
                  AssistantContent::Reasoning(reasoning),
                  AssistantContent::text("baz"),
                ]
                .into(),
              ),
              Message::User(vec![UserMessageContent::Text("qux".into())]),
            ],
            run_id: 0,
          }
        ]
      );
    }

    case(
      Event::Action(Action::Interrupt),
      TranscriptEntry::Interrupted,
    );

    case(
      Event::Agent {
        event: AgentEvent::Error("foo".into()),
        run_id: 0,
      },
      TranscriptEntry::Error("foo".into()),
    );
  }
}
