use super::*;

#[derive(Debug, PartialEq, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum ModelError {
  #[snafu(display("model name cannot be empty"))]
  EmptyName,
  #[snafu(display("model provider cannot be empty"))]
  EmptyProvider,
  #[snafu(display("model must be PROVIDER:MODEL"))]
  MissingSeparator,
}
