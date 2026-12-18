use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Model {
  pub(crate) name: String,
  pub(crate) provider: String,
}

impl Model {
  pub(crate) fn new(provider: &str, name: &str) -> Result<Self, ModelError> {
    let provider = provider.trim();

    ensure! {
      !provider.is_empty(),
      model_error::EmptyProvider,
    }

    let name = name.trim();

    ensure! {
      !name.is_empty(),
      model_error::EmptyName,
    }

    Ok(Self {
      name: name.into(),
      provider: provider.into(),
    })
  }
}

impl Default for Model {
  fn default() -> Self {
    Self {
      name: "local".into(),
      provider: "mock".into(),
    }
  }
}

impl Display for Model {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}:{}", self.provider, self.name)
  }
}

impl FromSql for Model {
  fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
    value
      .as_str()?
      .parse::<Self>()
      .map_err(|error| FromSqlError::Other(error.into()))
  }
}

impl FromStr for Model {
  type Err = ModelError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let (provider, name) = s.split_once(':').context(model_error::MissingSeparator)?;

    Self::new(provider, name)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parsing() {
    #[track_caller]
    fn case(s: &str, expected: &Result<Model, ModelError>) {
      assert_eq!(&s.parse::<Model>(), expected);
    }

    case(
      " foo : bar ",
      &Ok(Model {
        name: "bar".into(),
        provider: "foo".into(),
      }),
    );
    case(
      "foo:bar:baz",
      &Ok(Model {
        name: "bar:baz".into(),
        provider: "foo".into(),
      }),
    );
    case("foo", &Err(ModelError::MissingSeparator));
    case(" :bar", &Err(ModelError::EmptyProvider));
    case("foo: ", &Err(ModelError::EmptyName));
  }
}
