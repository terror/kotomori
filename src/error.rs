use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("failed to read `{}`", path.display()))]
  AgentsRead {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("system clock is before the unix epoch"))]
  Clock {
    backtrace: Option<Backtrace>,
    source: SystemTimeError,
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
    source: SchemaError,
  },
  #[snafu(display("database path `{}` has no parent directory", path.display()))]
  DatabaseParent {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[cfg_attr(not(unix), expect(dead_code))]
  #[snafu(display("failed to set permissions on `{}`", path.display()))]
  DatabasePermissions {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to resolve directory `{}`", path.display()))]
  DirectoryResolve {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("directory `{}` is not valid UTF-8", path.display()))]
  DirectoryUnicode {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("event channel closed"))]
  EventChannelClosed { backtrace: Option<Backtrace> },
  #[snafu(display("failed to determine home directory"))]
  HomeDir { backtrace: Option<Backtrace> },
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
  NotDirectory {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(transparent)]
  ProviderAuth {
    backtrace: Option<Backtrace>,
    source: AuthError,
  },
  #[snafu(transparent)]
  ProviderEnv {
    backtrace: Option<Backtrace>,
    source: EnvError,
  },
  #[snafu(transparent)]
  ProviderRef {
    backtrace: Option<Backtrace>,
    source: RefError,
  },
  #[snafu(transparent)]
  ProviderStream {
    backtrace: Option<Backtrace>,
    source: ProviderError,
  },
  #[snafu(display("failed to initialize async runtime"))]
  Runtime {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to insert session"))]
  SessionInsert {
    backtrace: Option<Backtrace>,
    source: rusqlite::Error,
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
  #[snafu(display("failed to update session `{id}`"))]
  SessionUpdate {
    backtrace: Option<Backtrace>,
    id: i64,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to list sessions"))]
  SessionsList {
    backtrace: Option<Backtrace>,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to create state directory `{}`", path.display()))]
  StateDirectory {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to enable bracketed paste"))]
  TerminalBracketedPaste {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to hide cursor"))]
  TerminalCursor {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to read terminal input: {message}"))]
  TerminalInput {
    backtrace: Option<Backtrace>,
    message: String,
  },
  #[snafu(display("failed to enable raw mode"))]
  TerminalRawMode {
    backtrace: Option<Backtrace>,
    source: io::Error,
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
  #[snafu(display("failed to decode `{name}` arguments"))]
  ToolArguments {
    backtrace: Option<Backtrace>,
    name: String,
    source: serde_json::Error,
  },
  #[snafu(display("unknown tool `{name}`"))]
  ToolUnknown {
    backtrace: Option<Backtrace>,
    name: String,
  },
  #[snafu(display("failed to begin database transaction"))]
  TransactionBegin {
    backtrace: Option<Backtrace>,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to commit database transaction"))]
  TransactionCommit {
    backtrace: Option<Backtrace>,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to serialize session transcript"))]
  TranscriptSerialize {
    backtrace: Option<Backtrace>,
    source: serde_json::Error,
  },
}
