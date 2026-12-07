use super::*;

#[test]
fn ctrl_t_opens_transcript_with_reasoning() -> Result {
  let collapsed = indoc! {
    "

    │ foo

    corge

    Thinking...

    grault

    │

    mock · reasoning · \
    "
  };

  Test::new()
    .model("mock:reasoning")
    .submit("foo")
    .expect_screen_contains(collapsed)
    .key(Key::CtrlT)
    .expect_screen_contains(indoc! {
      "
      │ foo

      corge

      Thinking...
        │ bar
        │ baz
        │ qux

      grault
      "
    })
    .expect_screen_contains("Transcript. Press ↑/↓ to scroll, Esc to close.")
    .key(Key::CtrlT)
    .expect_screen_contains(collapsed)
    .run()
}

#[test]
fn empty_reasoning_is_hidden() -> Result {
  #[track_caller]
  fn case(model: &str) -> Result {
    Test::new()
      .model(&format!("mock:{model}"))
      .submit("foo")
      .expect_screen_contains(&format!(
        indoc! {
          "

          Type a prompt. Press Ctrl-C to quit.

          │ foo

          │

          mock · {model} · \
          "
        },
        model = model,
      ))
      .key(Key::CtrlT)
      .expect_screen_contains("Esc to close.")
      .expect_screen_excludes("Thinking...")
      .run()
      .with_context(|| format!("model: {model:?}"))
  }

  for model in ["empty-reasoning", "encrypted-reasoning"] {
    case(model)?;
  }

  Ok(())
}

#[test]
fn reasoning_survives_interruption() -> Result {
  let expanded = indoc! {
    "
    │ foo

    bar

    Thinking...
      │ baz
      │ qux

    quux

    Thinking...
      │ quuz

    corge grault
    "
  };

  Test::new()
    .model("mock:unfinished-reasoning")
    .submit("foo")
    .expect_screen_contains(indoc! {
      "

      │ foo

      bar

      Thinking...

      quux

      Thinking...

      corge grault

      │

      mock · unfinished-reasoning · \
      "
    })
    .key(Key::CtrlT)
    .expect_screen_contains(expanded)
    .key(Key::CtrlT)
    .key(Key::CtrlC)
    .expect_screen_contains(indoc! {
      "

      │ foo

      bar

      Thinking...

      quux

      Thinking...

      corge grault

      ■ Conversation interrupted, tell the model what to do differently.

      │

      mock · unfinished-reasoning · \
      "
    })
    .key(Key::CtrlT)
    .expect_screen_contains(&format!(
      "{expanded}\n■ Conversation interrupted, tell the model what to do differently."
    ))
    .key(Key::CtrlT)
    .quit()
    .run()
}
