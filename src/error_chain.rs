use super::*;

pub(crate) struct ErrorChain<'a>(pub(crate) &'a dyn std::error::Error);

impl Display for ErrorChain<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for (i, error) in ChainCompat::new(self.0).enumerate() {
      if i > 0 {
        write!(f, ": ")?;
      }

      write!(f, "{error}")?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn display() {
    #[track_caller]
    fn case(error: &Error, expected: &str) {
      assert_eq!(ErrorChain(error).to_string(), expected);
    }

    case(&error::Mock { message: "foo" }.build(), "foo");

    case(
      &error::CurrentDir.into_error(io::Error::other("bar")),
      "failed to read current directory: bar",
    );
  }
}
