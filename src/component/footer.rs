use super::*;

#[derive(Debug)]
pub(crate) struct FooterComponent<'a> {
  pub(crate) directory: &'a Path,
  pub(crate) model: &'a Model,
}

impl View for FooterComponent<'_> {
  fn view(&self, _: u16) -> impl Component + '_ {
    let directory = DirectoryDisplay::new(self.directory);

    LineComponent::from([Span::styled(
      format!(
        "{} · {} · {directory}",
        self.model.provider, self.model.name
      ),
      theme::MUTED,
    )])
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rendering() {
    assert_eq!(
      FooterComponent {
        directory: &PathBuf::from("baz"),
        model: &Model::new("foo", "bar").unwrap()
      }
      .lines(80),
      [LineComponent::from([Span::styled(
        "foo · bar · baz",
        theme::MUTED
      )])]
    );
  }
}
