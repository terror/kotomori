use super::*;

#[test]
fn approval_prompt_approves_command() {
  #[track_caller]
  fn case(key: &str) {
    Test::new()
      .model("mock:approval-required-command")
      .submit("foo")
      .expect_screen_contains(indoc! {
        "

        ? Approve echo bar?
        y approve · n/Esc deny

        │

        mock · approval-required-command · \
        "
      })
      .type_text(key)
      .expect_screen_contains(indoc! {
        "

        │ foo

        baz

        ● Ran echo bar
          │ bar

        qux

        done

        │

        mock · approval-required-command · \
        "
      })
      .quit()
      .run();
  }

  case("y");
  case("Y");
}

#[test]
fn approval_prompt_denies_command() {
  #[track_caller]
  fn case(key: &[u8]) {
    Test::new()
      .model("mock:approval-required-command")
      .submit("foo")
      .expect_screen_contains("Approve echo bar?")
      .bytes(key)
      .expect_screen_contains(indoc! {
        "

        │ foo

        baz

        ● Failed running echo bar
          │ permission denied

        qux

        done

        │

        mock · approval-required-command · \
        "
      })
      .quit()
      .run();
  }

  case(b"n");
  case(b"N");
  case(Key::Escape.bytes());
}

#[test]
fn approval_prompt_escapes_control_characters() {
  Test::new()
    .model("mock:escaped-command")
    .submit("foo")
    .expect_screen_contains(indoc! {
      "

      ? Approve echo foo\\r\\u{1b}[2J\\n? y approve?
      y approve · n/Esc deny

      │

      mock · escaped-command · \
      "
    })
    .type_text("n")
    .expect_screen_contains(indoc! {
      "

      │ foo

      ● Failed running echo foo\\r\\u{1b}[2J\\n? y approve
        │ permission denied

      queued for mock:escaped-command: foo

      │

      mock · escaped-command · \
      "
    })
    .quit()
    .run();
}

#[test]
fn approval_prompt_waits_for_empty_composer() {
  Test::new()
    .model("mock:approval-required-command")
    .submit("foo")
    .expect_screen_contains("y approve · n/Esc deny")
    .type_text("xy")
    .expect_screen_contains(indoc! {
      "

      ? Approve echo bar?
      clear input to answer · Esc deny

      │ xy

      mock · approval-required-command · \
      "
    })
    .quit()
    .run();
}

#[test]
fn command_output_is_limited() {
  let directory = tempfile::tempdir().unwrap();

  fs::write(
    directory.path().join("foo"),
    format!("{}\n\nbar\nbaz\nqux\n", "foo".repeat(30)),
  )
  .unwrap();

  let command = if cfg!(windows) { "type foo" } else { "cat foo" };

  Test::new()
    .cwd(directory.path())
    .model("mock:command-output")
    .submit("foo")
    .expect_screen_contains(&format!("Approve {command}?"))
    .type_text("y")
    .expect_screen_contains(&format!(
      indoc! {
        "

        │ foo

        ● Ran {command}
          │ foofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoofoo...
          │ bar
          │ baz
          │ ... 1 more line

        queued for mock:command-output: foo

        │

        mock · command-output · \
        "
      },
      command = command,
    ))
    .quit()
    .run();
}

#[test]
fn ctrl_c_interrupts_active_approval() {
  Test::new()
    .model("mock:approval-required-command")
    .submit("foo")
    .expect_screen_contains("Approve echo bar?")
    .key(Key::CtrlC)
    .expect_screen_contains("Conversation interrupted")
    .type_text("bar")
    .expect_screen_contains(indoc! {
      "

      │ foo

      baz

      ● Failed running echo bar
        │ interrupted

      qux

      ■ Conversation interrupted, tell the model what to do differently.

      │ bar

      mock · approval-required-command · \
      "
    })
    .key(Key::CtrlC)
    .expect_exit(0)
    .run();
}

#[test]
fn failed_command_reports_output() {
  let directory = tempfile::tempdir().unwrap();

  fs::create_dir(directory.path().join("foo")).unwrap();

  Test::new()
    .cwd(directory.path())
    .model("mock:failed-command")
    .submit("foo")
    .expect_screen_contains("Approve echo bar&&echo baz>&2&&exit 1?")
    .type_text("y")
    .expect_screen_contains(indoc! {
      "

      │ foo

      ● Failed running echo bar&&echo baz>&2&&exit 1
        │ cwd foo
        │ exit 1
        │ bar
        │ baz

      queued for mock:failed-command: foo

      │

      mock · failed-command · \
      "
    })
    .run();
}

#[test]
fn yolo_skips_approval() {
  Test::new()
    .model("mock:approval-required-command")
    .argument("--yolo")
    .submit("foo")
    .expect_screen_contains("Ran echo bar")
    .expect_screen_contains("bar")
    .expect_screen_contains("done")
    .expect_screen_excludes("Approve echo bar?")
    .run();
}
