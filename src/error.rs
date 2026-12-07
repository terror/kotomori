use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(transparent)]
  Auth {
    backtrace: Option<Backtrace>,
    source: ::rig::providers::chatgpt::auth::AuthError,
  },
  #[snafu(display("failed to enable bracketed paste"))]
  BracketedPaste {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to load configuration"))]
  ConfigLoad {
    backtrace: Option<Backtrace>,
    source: confy::ConfyError,
  },
  #[snafu(display("failed to read current directory"))]
  CurrentDir {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to open database `{}`", path.display()))]
  DatabaseOpen {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    #[snafu(source(from(Error, Box::new)))]
    source: Box<Error>,
  },
  #[snafu(display("database path `{}` has no parent directory", path.display()))]
  DatabaseParent {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display(
    "database schema version {version} is unsupported; expected {expected}"
  ))]
  DatabaseSchemaVersion {
    backtrace: Option<Backtrace>,
    expected: usize,
    version: i64,
  },
  #[snafu(display("failed to resolve directory `{}`", path.display()))]
  DirectoryResolve {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("directory `{}` is not valid UTF-8", path.display()))]
  DirectoryUtf8 {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(transparent)]
  Environment {
    backtrace: Option<Backtrace>,
    source: ::rig::client::EnvError,
  },
  #[snafu(display("event channel closed"))]
  EventChannelClosed { backtrace: Option<Backtrace> },
  #[snafu(display("failed to hide cursor"))]
  HideCursor {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to determine home directory"))]
  HomeDir { backtrace: Option<Backtrace> },
  #[snafu(display("failed to apply database migration {version}"))]
  Migration {
    backtrace: Option<Backtrace>,
    source: rusqlite::Error,
    version: usize,
  },
  #[snafu(display("{message}"))]
  Mock {
    backtrace: Option<Backtrace>,
    message: String,
  },
  #[snafu(transparent)]
  Model {
    backtrace: Option<Backtrace>,
    source: ModelError,
  },
  #[snafu(display("`{}` is not a directory", path.display()))]
  NotADirectory {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("failed to set permissions on `{}`", path.display()))]
  Permissions {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(transparent)]
  Provider {
    backtrace: Option<Backtrace>,
    source: ::rig::ProviderError,
  },
  #[snafu(transparent)]
  ProviderRef {
    backtrace: Option<Backtrace>,
    source: ::rig::providers::registry::RefError,
  },
  #[snafu(display("failed to enable raw mode"))]
  RawMode {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to read {}", path.display()))]
  ReadAgents {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to initialize async runtime"))]
  Runtime {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to serialize session transcript"))]
  SerializeTranscript {
    backtrace: Option<Backtrace>,
    source: serde_json::Error,
  },
  #[snafu(display("failed to load session `{id}`"))]
  SessionLoad {
    backtrace: Option<Backtrace>,
    id: i64,
    source: rusqlite::Error,
  },
  #[snafu(display("session `{id}` no longer exists"))]
  SessionMissing {
    backtrace: Option<Backtrace>,
    id: i64,
  },
  #[snafu(transparent)]
  Sqlite {
    backtrace: Option<Backtrace>,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to create state directory {}", path.display()))]
  StateDirectory {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to read terminal input: {message}"))]
  TerminalInput {
    backtrace: Option<Backtrace>,
    message: String,
  },
  #[snafu(display("failed to read terminal size"))]
  TerminalSize {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to write to terminal"))]
  TerminalWrite {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("system clock is before the unix epoch"))]
  Time {
    backtrace: Option<Backtrace>,
    source: SystemTimeError,
  },
  #[snafu(display("failed to decode `{name}` arguments"))]
  ToolArguments {
    backtrace: Option<Backtrace>,
    name: String,
    source: serde_json::Error,
  },
  #[snafu(transparent)]
  ToolName {
    backtrace: Option<Backtrace>,
    source: ::rig::message::EmptyToolName,
  },
  #[snafu(display("unknown tool `{name}`"))]
  UnknownTool {
    backtrace: Option<Backtrace>,
    name: String,
  },
}

impl From<mpsc::error::SendError<Event>> for Error {
  fn from(_: mpsc::error::SendError<Event>) -> Self {
    EventChannelClosed.build()
  }
}
