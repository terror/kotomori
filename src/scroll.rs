use super::*;

#[derive(Debug, Default)]
pub(crate) struct Scroll {
  pub(crate) offset: Cell<usize>,
}

impl Scroll {
  pub(crate) fn update(&self, focus: Range<usize>, height: usize, rows: usize) {
    if height == 0 {
      return;
    }

    let start = focus.start.min(rows.saturating_sub(1));

    let end = focus.end.min(rows).min(start.saturating_add(height));

    self.offset.set(
      self
        .offset
        .get()
        .min(start)
        .max(end.saturating_sub(height))
        .min(rows.saturating_sub(height)),
    );
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn follows_focus_and_clamps_after_resizing() {
    #[track_caller]
    fn case(
      scroll: &Scroll,
      focus: Range<usize>,
      height: usize,
      rows: usize,
      expected: usize,
    ) {
      scroll.update(focus, height, rows);

      assert_eq!(scroll.offset.get(), expected);
    }

    let scroll = Scroll::default();

    case(&scroll, 0..1, 3, 5, 0);
    case(&scroll, 2..3, 3, 5, 0);
    case(&scroll, 3..4, 3, 5, 1);
    case(&scroll, 2..3, 3, 5, 1);
    case(&scroll, 0..1, 3, 5, 0);
    case(&scroll, 4..5, 3, 5, 2);
    case(&scroll, 2..3, 0, 5, 2);
    case(&scroll, 2..3, 3, 5, 2);
    case(&scroll, 3..4, 1, 5, 3);
    case(&scroll, 3..4, 4, 5, 1);
    case(&scroll, 1..2, 4, 2, 0);
    case(&scroll, 0..0, 4, 0, 0);
    case(&scroll, 4..6, 4, 8, 2);
    case(&scroll, 1..4, 4, 8, 1);
    case(&scroll, 4..8, 2, 8, 4);
    case(&scroll, 4..8, 4, 8, 4);
    case(&scroll, 20..21, 3, 6, 3);
    case(&scroll, 0..0, 3, 0, 0);
  }
}
