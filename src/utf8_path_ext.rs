use super::*;

pub(crate) trait Utf8PathExt {
  fn clean(&self) -> Utf8PathBuf;
}

impl Utf8PathExt for Utf8Path {
  fn clean(&self) -> Utf8PathBuf {
    let mut components = Vec::new();

    for component in self.components() {
      match component {
        Utf8Component::CurDir => {}
        Utf8Component::ParentDir => match components.last() {
          Some(Utf8Component::Normal(_)) => {
            components.pop();
          }
          Some(Utf8Component::RootDir) => {}
          _ => components.push(component),
        },
        _ => components.push(component),
      }
    }

    if components.is_empty() {
      components.push(Utf8Component::CurDir);
    }

    components.into_iter().collect()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, std::path::MAIN_SEPARATOR_STR};

  #[test]
  fn clean() {
    #[track_caller]
    fn case(path: &str, expected: &str) {
      let expected = expected.replace('/', MAIN_SEPARATOR_STR);

      assert_eq!(Utf8Path::new(path).clean().as_str(), expected);
    }

    case("", ".");
    case("././.", ".");
    case("foo", "foo");
    case("./foo/./bar//", "foo/bar");
    case("foo/..", ".");
    case("./..", "..");
    case("../../foo/..", "../..");
    case("foo/../../bar", "../bar");
    case("/", "/");
    case("/../..", "/");
    case("/foo/../../bar", "/bar");

    #[cfg(unix)]
    {
      case("//foo//bar//", "/foo/bar");
      case(r"foo\bar/..", ".");
    }

    #[cfg(windows)]
    {
      case("C:..", "C:..");
      case(r"C:foo\..", "C:");
      case(r"C:foo\..\..\bar", r"C:..\bar");
      case(r"C:\foo\..\..\bar", r"C:\bar");
      case(r"\\foo\bar\..", r"\\foo\bar\");
      case(r"\\?\C:\foo\.\bar\..\..\..", r"\\?\C:\");
      case(r"\\?\UNC\foo\bar\baz\..\..", r"\\?\UNC\foo\bar\");
      case(r"\\?\foo\bar\..\..", r"\\?\foo\");
      case(r"\\.\foo\bar\..\..", r"\\.\foo\");
    }
  }
}
