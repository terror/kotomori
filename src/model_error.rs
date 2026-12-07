use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum ModelError {
  #[snafu(display("model must be PROVIDER:MODEL"))]
  Format,
  #[snafu(display("model name cannot be empty"))]
  NameEmpty,
  #[snafu(display("model provider cannot be empty"))]
  ProviderEmpty,
}
