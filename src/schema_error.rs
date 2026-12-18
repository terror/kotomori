use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum SchemaError {
  #[snafu(display("failed to apply database migration {version}"))]
  Migration {
    source: rusqlite::Error,
    version: usize,
  },
  #[snafu(transparent)]
  Sqlite { source: rusqlite::Error },
  #[snafu(display("database schema version {version} is unsupported; expected {expected}"))]
  UnsupportedVersion { expected: usize, version: i64 },
}
