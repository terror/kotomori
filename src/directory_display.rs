use super::*;

pub(crate) struct DirectoryDisplay<'a> {
  home: Option<Utf8PathBuf>,
  path: &'a Utf8Path,
}

impl<'a> DirectoryDisplay<'a> {
  fn format_relative(relative: &Utf8Path) -> String {
    if relative.as_str().is_empty() {
      "~".to_owned()
    } else {
      Utf8Path::new("~").join(relative).to_string()
    }
  }

  pub(crate) fn new(path: &'a Utf8Path) -> Self {
    Self::with_home(
      path,
      env::home_dir().and_then(|home| Utf8PathBuf::from_path_buf(home).ok()),
    )
  }

  fn with_home(path: &'a Utf8Path, home: Option<Utf8PathBuf>) -> Self {
    Self { home, path }
  }
}

impl Display for DirectoryDisplay<'_> {
  fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
    let path = self.path.clean();

    let Some(home) = self.home.as_ref().map(|home| home.clean()) else {
      return write!(f, "{path}");
    };

    match path.strip_prefix(home).ok() {
      Some(relative) => write!(f, "{}", Self::format_relative(relative)),
      None => write!(f, "{path}"),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn cleans_before_matching_home() {
    assert_eq!(
      DirectoryDisplay::with_home(Utf8Path::new("/foo/bar/../baz"), Some("/foo".into()),)
        .to_string(),
      Utf8Path::new("~").join("baz").to_string(),
    );
  }

  #[test]
  fn cleans_parent_components() {
    assert_eq!(
      DirectoryDisplay::new(Utf8Path::new("foo/bar/..")).to_string(),
      "foo"
    );
  }

  #[test]
  fn displays_absolute_path() {
    assert_eq!(
      DirectoryDisplay::new(Utf8Path::new("/foo/./bar")).to_string(),
      Utf8Path::new("/foo/bar").clean().to_string(),
    );
  }

  #[test]
  fn displays_child_of_home_with_tilde() {
    assert_eq!(
      DirectoryDisplay::with_home(Utf8Path::new("/foo/bar"), Some("/foo".into())).to_string(),
      Utf8Path::new("~").join("bar").to_string(),
    );
  }

  #[test]
  fn displays_home_as_tilde() {
    assert_eq!(
      DirectoryDisplay::with_home(Utf8Path::new("/foo"), Some("/foo".into())).to_string(),
      "~",
    );
  }

  #[test]
  fn displays_path_outside_home() {
    assert_eq!(
      DirectoryDisplay::with_home(Utf8Path::new("/bar"), Some("/foo".into())).to_string(),
      Utf8Path::new("/bar").clean().to_string(),
    );
  }

  #[test]
  fn displays_relative_path() {
    assert_eq!(
      DirectoryDisplay::new(Utf8Path::new("foo/./bar")).to_string(),
      Utf8Path::new("foo").join("bar").to_string(),
    );
  }
}
