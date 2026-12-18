#[derive(Debug, Default)]
pub(crate) struct Selection {
  index: usize,
}

impl Selection {
  pub(crate) fn clamp(&mut self, len: usize) {
    self.index = self.index(len).unwrap_or_default();
  }

  pub(crate) fn index(&self, len: usize) -> Option<usize> {
    len.checked_sub(1).map(|last| self.index.min(last))
  }

  pub(crate) fn select_next(&mut self, len: usize) {
    self.index = self.index(len).map_or(0, |index| (index + 1) % len);
  }

  pub(crate) fn select_previous(&mut self, len: usize) {
    self.index = match self.index(len) {
      Some(0) => len - 1,
      Some(index) => index - 1,
      None => 0,
    };
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn selection() {
    let mut selection = Selection::default();

    assert_eq!(selection.index(0), None);

    selection.select_previous(3);
    assert_eq!(selection.index(3), Some(2));

    selection.select_next(3);
    assert_eq!(selection.index(3), Some(0));

    selection.select_next(3);
    assert_eq!(selection.index(3), Some(1));

    selection.select_previous(3);
    assert_eq!(selection.index(3), Some(0));

    selection.select_previous(3);
    assert_eq!(selection.index(1), Some(0));

    selection.clamp(1);
    assert_eq!(selection.index(3), Some(0));

    selection.select_next(0);
    assert_eq!(selection.index(3), Some(0));

    selection.select_previous(0);
    assert_eq!(selection.index(3), Some(0));
  }
}
