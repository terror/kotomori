use super::*;

#[derive(Debug)]
pub(crate) struct ListComponent<'a, C> {
  pub(crate) items: Vec<C>,
  pub(crate) scroll: &'a Scroll,
  pub(crate) selected: Option<usize>,
}

impl<C: Component> Component for ListComponent<'_, C> {
  fn height(&self, width: u16) -> u16 {
    self
      .items
      .iter()
      .map(|item| item.height(width))
      .fold(0, u16::saturating_add)
  }

  fn render(&self, area: Rect, buffer: &mut Buffer) {
    let (rows, focus) = self.items.iter().enumerate().fold(
      (Vec::new(), 0..0),
      |(mut rows, focus), (index, item)| {
        let start = rows.len();

        rows.extend(item.lines(area.width));

        let focus = if self.selected == Some(index) {
          start..rows.len()
        } else {
          focus
        };

        (rows, focus)
      },
    );

    self
      .scroll
      .update(focus, usize::from(area.height), rows.len());

    for (y, row) in (area.top()..area.bottom())
      .zip(rows.into_iter().skip(self.scroll.offset.get()))
    {
      row.render(Rect::new(area.x, y, area.width, 1), buffer);
    }
  }
}
