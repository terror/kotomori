use super::*;

#[derive(Debug)]
pub(crate) struct Renderer<W: Write = BufWriter<Stdout>> {
  current: Option<Frame>,
  fullscreen: Option<Frame>,
  stdout: W,
}

impl Renderer {
  pub(crate) fn new() -> Result<Self> {
    enable_raw_mode().context("failed to enable raw mode")?;

    let mut renderer = Self {
      current: None,
      fullscreen: None,
      stdout: BufWriter::new(io::stdout()),
    };

    queue!(renderer.stdout, Hide).context("failed to hide cursor")?;

    crossterm::execute!(renderer.stdout, EnableBracketedPaste)
      .or_else(|error| {
        if error.kind() == io::ErrorKind::Unsupported {
          Ok(())
        } else {
          Err(error)
        }
      })
      .context("failed to enable bracketed paste")?;

    Ok(renderer)
  }
}

impl<W: Write> Renderer<W> {
  pub(crate) fn draw(
    &mut self,
    render: impl FnOnce(Dimensions, bool) -> Output,
  ) -> Result {
    let (width, height) =
      crossterm_terminal::size().context("failed to read terminal size")?;

    let dimensions = Dimensions {
      height: usize::from(height),
      width,
    };

    let reset = self
      .current
      .as_ref()
      .is_none_or(|current| current.dimensions != dimensions);

    match render(dimensions, reset) {
      Output::Fullscreen(mut lines) => {
        lines.truncate(dimensions.height);

        self.draw_fullscreen(Frame::new(Self::encode(lines), dimensions))?;
      }
      Output::Inline {
        clear,
        history,
        live,
      } => {
        self.draw_frame(
          clear,
          &Self::encode(history),
          Frame::new(Self::encode(live), dimensions),
        )?;
      }
    }

    self.stdout.flush()?;

    Ok(())
  }

  fn draw_frame(
    &mut self,
    clear: bool,
    history: &[String],
    mut next: Frame,
  ) -> Result {
    if self.fullscreen.take().is_some() {
      queue!(self.stdout, LeaveAlternateScreen)?;
    }

    if clear || !history.is_empty() {
      return self.insert(clear, history, next);
    }

    let Some(current) = self.current.as_ref() else {
      self.stdout.begin_synchronized_update()?;
      self.stdout.write_lines(&next.lines)?;
      self.stdout.end_synchronized_update()?;

      self.current = Some(next);

      return Ok(());
    };

    let Some(plan) = RenderPlan::between(current, &next) else {
      return Ok(());
    };

    self.stdout.begin_synchronized_update()?;

    let current = match plan {
      RenderPlan::Full => {
        self.stdout.clear_screen()?;

        self.stdout.write_lines(&next.lines)?;

        next
      }
      RenderPlan::Patch(patch) => {
        self
          .stdout
          .move_to_row(current.last_row(), patch.move_target_row)?;

        if patch.prepend_line_feed {
          write!(self.stdout, "\r\n")?;
        }

        for row in patch.changed.first..=patch.changed.last {
          if row > patch.changed.first {
            write!(self.stdout, "\r\n")?;
          }

          self
            .stdout
            .replace_line(next.lines.get(row).map(String::as_str))?;
        }

        self
          .stdout
          .move_to_row(patch.changed.last, next.last_row())?;

        next.viewport_top = patch.viewport_top;

        next
      }
    };

    self.stdout.end_synchronized_update()?;

    self.current = Some(current);

    Ok(())
  }

  fn draw_fullscreen(&mut self, next: Frame) -> Result {
    self.stdout.begin_synchronized_update()?;

    let previous = match self.fullscreen.take() {
      Some(previous) if previous.dimensions == next.dimensions => {
        Some(previous)
      }
      Some(_) => {
        queue!(self.stdout, Clear(ClearType::All))?;
        None
      }
      None => {
        queue!(self.stdout, EnterAlternateScreen, Clear(ClearType::All))?;
        None
      }
    };

    let rows = previous.as_ref().map_or(0, Frame::len).max(next.len());

    for row in 0..rows {
      let line = next.lines.get(row);

      if previous
        .as_ref()
        .is_some_and(|previous| previous.lines.get(row) == line)
      {
        continue;
      }

      queue!(
        self.stdout,
        MoveTo(0, u16::try_from(row).unwrap_or(u16::MAX))
      )?;

      self.stdout.replace_line(line.map(String::as_str))?;
    }

    self.stdout.end_synchronized_update()?;

    self.fullscreen = Some(next);

    Ok(())
  }

  fn encode(lines: Vec<LineComponent>) -> Vec<String> {
    lines
      .into_iter()
      .map(|line| format!("{line}{}", anstyle::Reset.render()))
      .collect()
  }

  fn insert(&mut self, clear: bool, history: &[String], next: Frame) -> Result {
    self.stdout.begin_synchronized_update()?;

    let stale = match &self.current {
      Some(current) if !clear && current.dimensions == next.dimensions => {
        self
          .stdout
          .move_to_row(current.last_row(), current.viewport_top)?;

        current.len().max(1) - current.viewport_top
      }
      Some(_) => {
        self.stdout.clear_screen()?;
        0
      }
      None => 0,
    };

    for line in history {
      self.stdout.replace_line(Some(line))?;
      write!(self.stdout, "\r\n")?;
    }

    if next.lines.is_empty() {
      self.stdout.replace_line(None)?;
    } else {
      self.stdout.write_lines(&next.lines)?;
    }

    let extra = stale.saturating_sub(history.len() + next.len().max(1));

    for _ in 0..extra {
      write!(self.stdout, "\r\n")?;
      self.stdout.replace_line(None)?;
    }

    self.stdout.move_to_row(extra, 0)?;

    self.stdout.end_synchronized_update()?;

    self.current = Some(next);

    Ok(())
  }
}

impl<W: Default + Write> Default for Renderer<W> {
  fn default() -> Self {
    Self {
      current: None,
      fullscreen: None,
      stdout: W::default(),
    }
  }
}

#[cfg(not(test))]
impl<W: Write> Drop for Renderer<W> {
  fn drop(&mut self) {
    let _ = self.stdout.end_synchronized_update();

    if self.fullscreen.is_some() {
      let _ = queue!(self.stdout, LeaveAlternateScreen);
    }

    let _ = crossterm::execute!(
      self.stdout,
      crossterm_event::DisableBracketedPaste,
      crossterm::cursor::MoveToColumn(0),
      crossterm::cursor::MoveToNextLine(1),
      crossterm::cursor::Show,
    );

    let _ = self.stdout.flush();

    if let Err(error) = crossterm::terminal::disable_raw_mode() {
      eprintln!("failed to restore terminal: {error}");
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  type TestRenderer = Renderer<Vec<u8>>;

  #[test]
  fn appending_blank_line_scrolls() {
    let frame = Frame::new(
      vec!["foo".into()],
      Dimensions {
        height: 1,
        width: 80,
      },
    );

    let mut renderer = TestRenderer {
      current: Some(frame),
      ..Default::default()
    };

    renderer
      .draw_frame(
        false,
        &[],
        Frame::new(
          vec!["foo".into(), String::new()],
          Dimensions {
            height: 1,
            width: 80,
          },
        ),
      )
      .unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.clone()).unwrap(),
      "\x1b[?2026h\r\n\x1b[1G\x1b[2K\x1b[?2026l",
    );

    assert_eq!(renderer.current.as_ref().unwrap().viewport_top, 1,);
  }

  #[test]
  fn appending_lines_scrolls() {
    let frame = Frame::new(
      vec!["foo".into()],
      Dimensions {
        height: 24,
        width: 80,
      },
    );

    let mut renderer = TestRenderer {
      current: Some(frame),
      ..Default::default()
    };

    renderer
      .draw_frame(
        false,
        &[],
        Frame::new(
          vec!["foo".into(), "bar".into()],
          Dimensions {
            height: 24,
            width: 80,
          },
        ),
      )
      .unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.clone()).unwrap(),
      "\x1b[?2026h\r\n\x1b[1G\x1b[2Kbar\x1b[?2026l",
    );

    assert_eq!(renderer.current.as_ref().unwrap().viewport_top, 0);
  }

  #[test]
  fn appending_past_viewport_scrolls_instead_of_redrawing() {
    let frame = Frame::new(
      vec!["foo".into(), "bar".into()],
      Dimensions {
        height: 1,
        width: 80,
      },
    );

    let mut renderer = TestRenderer {
      current: Some(frame),
      ..Default::default()
    };

    renderer
      .draw_frame(
        false,
        &[],
        Frame::new(
          vec!["foo".into(), "bar".into(), "baz".into()],
          Dimensions {
            height: 1,
            width: 80,
          },
        ),
      )
      .unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.clone()).unwrap(),
      "\x1b[?2026h\r\n\x1b[1G\x1b[2Kbaz\x1b[?2026l",
    );

    assert_eq!(renderer.current.as_ref().unwrap().viewport_top, 2,);
  }

  #[test]
  fn clears_visible_lines_when_frame_becomes_empty() {
    let frame = Frame::new(
      vec!["foo".into()],
      Dimensions {
        height: 24,
        width: 80,
      },
    );

    let mut renderer = TestRenderer {
      current: Some(frame),
      ..Default::default()
    };

    renderer
      .draw_frame(
        false,
        &[],
        Frame::new(
          Vec::new(),
          Dimensions {
            height: 24,
            width: 80,
          },
        ),
      )
      .unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.clone()).unwrap(),
      "\x1b[?2026h\x1b[1G\x1b[2K\x1b[?2026l",
    );

    assert_eq!(
      renderer.current.as_ref().unwrap().lines,
      Vec::<String>::new(),
    );
  }

  #[test]
  fn initial_render_prepares_lines_without_clearing() {
    let mut renderer = TestRenderer::default();

    renderer
      .draw_frame(
        false,
        &[],
        Frame::new(
          vec!["foo".into(), "bar".into()],
          Dimensions {
            height: 10,
            width: 80,
          },
        ),
      )
      .unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.clone()).unwrap(),
      "\x1b[?2026h\x1b[1G\x1b[2Kfoo\r\n\x1b[1G\x1b[2Kbar\x1b[?2026l",
    );
  }

  #[test]
  fn fullscreen() {
    let frame = |lines: &[&str]| {
      Frame::new(
        lines.iter().map(ToString::to_string).collect(),
        Dimensions {
          height: 24,
          width: 80,
        },
      )
    };

    let mut renderer = TestRenderer::default();

    renderer.draw_fullscreen(frame(&["foo", "bar"])).unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.split_off(0)).unwrap(),
      "\x1b[?2026h\x1b[?1049h\x1b[2J\x1b[1;1H\x1b[1G\x1b[2Kfoo\x1b[2;1H\x1b[1G\x1b[2Kbar\x1b[?2026l",
    );

    renderer.draw_fullscreen(frame(&["foo", "baz"])).unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.split_off(0)).unwrap(),
      "\x1b[?2026h\x1b[2;1H\x1b[1G\x1b[2Kbaz\x1b[?2026l",
    );

    renderer.draw_frame(false, &[], frame(&["qux"])).unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.split_off(0)).unwrap(),
      "\x1b[?1049l\x1b[?2026h\x1b[1G\x1b[2Kqux\x1b[?2026l",
    );
  }

  #[test]
  fn inserting_history() {
    #[track_caller]
    fn case(
      current: Option<(&[&str], usize)>,
      clear: bool,
      history: &[&str],
      next: (&[&str], usize),
      expected: &str,
    ) {
      fn frame((lines, height): (&[&str], usize)) -> Frame {
        Frame::new(
          lines.iter().map(ToString::to_string).collect(),
          Dimensions { height, width: 80 },
        )
      }

      let mut renderer = TestRenderer {
        current: current.map(frame),
        ..Default::default()
      };

      renderer
        .draw_frame(
          clear,
          &history.iter().map(ToString::to_string).collect::<Vec<_>>(),
          frame(next),
        )
        .unwrap();

      assert_eq!(String::from_utf8(renderer.stdout).unwrap(), expected);
    }

    case(
      None,
      false,
      &["foo"],
      (&["bar"], 24),
      "\x1b[?2026h\x1b[1G\x1b[2Kfoo\r\n\x1b[1G\x1b[2Kbar\x1b[?2026l",
    );

    case(
      Some((&["foo", "bar"], 24)),
      false,
      &["baz"],
      (&["qux"], 24),
      "\x1b[?2026h\x1b[1A\x1b[1G\x1b[2Kbaz\r\n\x1b[1G\x1b[2Kqux\x1b[?2026l",
    );

    case(
      Some((&["foo", "bar", "baz"], 24)),
      false,
      &["qux"],
      (&[], 24),
      "\x1b[?2026h\x1b[2A\x1b[1G\x1b[2Kqux\r\n\x1b[1G\x1b[2K\r\n\x1b[1G\x1b[2K\x1b[1A\x1b[?2026l",
    );

    case(
      Some((&["foo", "bar", "baz"], 2)),
      false,
      &["qux"],
      (&["quux"], 2),
      "\x1b[?2026h\x1b[1A\x1b[1G\x1b[2Kqux\r\n\x1b[1G\x1b[2Kquux\x1b[?2026l",
    );

    case(
      Some((&["foo"], 24)),
      true,
      &["bar"],
      (&["baz"], 24),
      "\x1b[?2026h\x1b[2J\x1b[1;1H\x1b[3J\x1b[1G\x1b[2Kbar\r\n\x1b[1G\x1b[2Kbaz\x1b[?2026l",
    );

    case(
      Some((&["foo"], 24)),
      false,
      &["bar"],
      (&["baz"], 25),
      "\x1b[?2026h\x1b[2J\x1b[1;1H\x1b[3J\x1b[1G\x1b[2Kbar\r\n\x1b[1G\x1b[2Kbaz\x1b[?2026l",
    );
  }

  #[test]
  fn patches_when_shrink_moves_viewport_up() {
    let frame = Frame::new(
      vec![
        "foo".into(),
        "bar".into(),
        "baz".into(),
        "qux".into(),
        "quux".into(),
      ],
      Dimensions {
        height: 3,
        width: 80,
      },
    );

    let mut renderer = TestRenderer {
      current: Some(frame),
      ..Default::default()
    };

    renderer
      .draw_frame(
        false,
        &[],
        Frame::new(
          vec!["foo".into(), "bar".into(), "bob".into(), "qux".into()],
          Dimensions {
            height: 3,
            width: 80,
          },
        ),
      )
      .unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.clone()).unwrap(),
      "\x1b[?2026h\x1b[2A\x1b[1G\x1b[2Kbob\r\n\x1b[1G\x1b[2Kqux\r\n\x1b[1G\x1b[2K\x1b[1A\x1b[?2026l",
    );

    assert_eq!(renderer.current.as_ref().unwrap().viewport_top, 2,);
  }

  #[test]
  fn redraws_only_changed_line() {
    let frame = Frame::new(
      vec!["foo".into(), "bar".into(), "baz".into()],
      Dimensions {
        height: 24,
        width: 80,
      },
    );

    let mut renderer = TestRenderer {
      current: Some(frame),
      ..Default::default()
    };

    renderer
      .draw_frame(
        false,
        &[],
        Frame::new(
          vec!["foo".into(), "qux".into(), "baz".into()],
          Dimensions {
            height: 24,
            width: 80,
          },
        ),
      )
      .unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.clone()).unwrap(),
      "\x1b[?2026h\x1b[1A\x1b[1G\x1b[2Kqux\x1b[1B\x1b[?2026l",
    );

    assert_eq!(renderer.current.as_ref().unwrap().viewport_top, 0);
  }

  #[test]
  fn redraws_screen_when_changed_line_is_above_viewport() {
    let frame = Frame::new(
      vec!["foo".into(), "bar".into(), "baz".into()],
      Dimensions {
        height: 2,
        width: 80,
      },
    );

    let mut renderer = TestRenderer {
      current: Some(frame),
      ..Default::default()
    };

    renderer
      .draw_frame(
        false,
        &[],
        Frame::new(
          vec!["qux".into(), "bar".into(), "baz".into()],
          Dimensions {
            height: 2,
            width: 80,
          },
        ),
      )
      .unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.clone()).unwrap(),
      "\x1b[?2026h\x1b[2J\x1b[1;1H\x1b[3J\x1b[1G\x1b[2Kqux\r\n\x1b[1G\x1b[2Kbar\r\n\x1b[1G\x1b[2Kbaz\x1b[?2026l",
    );
  }

  #[test]
  fn redraws_screen_when_height_changes() {
    let frame = Frame::new(
      vec!["foo".into()],
      Dimensions {
        height: 24,
        width: 80,
      },
    );

    let mut renderer = TestRenderer {
      current: Some(frame),
      ..Default::default()
    };

    renderer
      .draw_frame(
        false,
        &[],
        Frame::new(
          vec!["foo".into(), "bar".into()],
          Dimensions {
            height: 25,
            width: 80,
          },
        ),
      )
      .unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.clone()).unwrap(),
      "\x1b[?2026h\x1b[2J\x1b[1;1H\x1b[3J\x1b[1G\x1b[2Kfoo\r\n\x1b[1G\x1b[2Kbar\x1b[?2026l",
    );
  }

  #[test]
  fn redraws_screen_when_height_changes_without_line_changes() {
    let frame = Frame::new(
      vec![
        "foo".into(),
        "bar".into(),
        "baz".into(),
        "qux".into(),
        "quux".into(),
      ],
      Dimensions {
        height: 3,
        width: 80,
      },
    );

    let mut renderer = TestRenderer {
      current: Some(frame.clone()),
      ..Default::default()
    };

    renderer
      .draw_frame(
        false,
        &[],
        Frame::new(
          frame.lines,
          Dimensions {
            height: 4,
            width: 80,
          },
        ),
      )
      .unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.clone()).unwrap(),
      "\x1b[?2026h\x1b[2J\x1b[1;1H\x1b[3J\x1b[1G\x1b[2Kfoo\r\n\x1b[1G\x1b[2Kbar\r\n\x1b[1G\x1b[2Kbaz\r\n\x1b[1G\x1b[2Kqux\r\n\x1b[1G\x1b[2Kquux\x1b[?2026l",
    );

    assert_eq!(renderer.current.as_ref().unwrap().viewport_top, 1,);
  }

  #[test]
  fn redraws_screen_when_width_changes() {
    let frame = Frame::new(
      vec!["foo".into()],
      Dimensions {
        height: 24,
        width: 80,
      },
    );

    let mut renderer = TestRenderer {
      current: Some(frame),
      ..Default::default()
    };

    renderer
      .draw_frame(
        false,
        &[],
        Frame::new(
          vec!["foo".into(), "bar".into()],
          Dimensions {
            height: 24,
            width: 81,
          },
        ),
      )
      .unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.clone()).unwrap(),
      "\x1b[?2026h\x1b[2J\x1b[1;1H\x1b[3J\x1b[1G\x1b[2Kfoo\r\n\x1b[1G\x1b[2Kbar\x1b[?2026l",
    );
  }

  #[test]
  fn removes_deleted_tail_lines() {
    let frame = Frame::new(
      vec!["foo".into(), "bar".into(), "baz".into()],
      Dimensions {
        height: 24,
        width: 80,
      },
    );

    let mut renderer = TestRenderer {
      current: Some(frame),
      ..Default::default()
    };

    renderer
      .draw_frame(
        false,
        &[],
        Frame::new(
          vec!["foo".into()],
          Dimensions {
            height: 24,
            width: 80,
          },
        ),
      )
      .unwrap();

    assert_eq!(
      String::from_utf8(renderer.stdout.clone()).unwrap(),
      "\x1b[?2026h\x1b[1A\x1b[1G\x1b[2K\r\n\x1b[1G\x1b[2K\x1b[2A\x1b[?2026l",
    );
  }
}
