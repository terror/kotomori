use super::*;

pub(crate) trait WriteExt {
  fn begin_synchronized_update(&mut self) -> io::Result<()>;
  fn clear_screen(&mut self) -> io::Result<()>;
  fn end_synchronized_update(&mut self) -> io::Result<()>;
  fn move_to_row(&mut self, current: usize, target: usize) -> io::Result<()>;
  fn replace_line(&mut self, line: Option<&str>) -> io::Result<()>;
  fn write_lines(&mut self, lines: &[String]) -> io::Result<()>;
}

impl<T: Write> WriteExt for T {
  fn begin_synchronized_update(&mut self) -> io::Result<()> {
    queue!(self, BeginSynchronizedUpdate)?;

    Ok(())
  }

  fn clear_screen(&mut self) -> io::Result<()> {
    queue!(
      self,
      Clear(ClearType::All),
      MoveTo(0, 0),
      Clear(ClearType::Purge)
    )?;

    Ok(())
  }

  fn end_synchronized_update(&mut self) -> io::Result<()> {
    queue!(self, EndSynchronizedUpdate)?;

    Ok(())
  }

  fn move_to_row(&mut self, current: usize, target: usize) -> io::Result<()> {
    if current > target {
      queue!(
        self,
        MoveUp(u16::try_from(current - target).unwrap_or(u16::MAX))
      )?;
    } else if target > current {
      queue!(
        self,
        MoveDown(u16::try_from(target - current).unwrap_or(u16::MAX))
      )?;
    }

    Ok(())
  }

  fn replace_line(&mut self, line: Option<&str>) -> io::Result<()> {
    queue!(self, MoveToColumn(0), Clear(ClearType::CurrentLine))?;

    if let Some(line) = line {
      write!(self, "{line}")?;
    }

    Ok(())
  }

  fn write_lines(&mut self, lines: &[String]) -> io::Result<()> {
    for (index, line) in lines.iter().enumerate() {
      if index > 0 {
        write!(self, "\r\n")?;
      }

      self.replace_line(Some(line))?;
    }

    Ok(())
  }
}
