use {
  action::Action,
  agent::Agent,
  agent_activity::AgentActivity,
  agent_event::AgentEvent,
  agent_message::AgentMessage,
  app::App,
  approval_policy::ApprovalPolicy,
  approval_request::ApprovalRequest,
  arguments::Arguments,
  camino::{Utf8Component, Utf8Path, Utf8PathBuf},
  changed_range::ChangedRange,
  clap::{Args, Parser, ValueHint},
  clipboard::Clipboard,
  command::Command,
  command_child::CommandChild,
  command_executor::CommandExecutor,
  component::{LineComponent, ViewComponent},
  composer::Composer,
  config::Config,
  crossterm::{
    cursor::{Hide, MoveDown, MoveTo, MoveToColumn, MoveUp},
    event::{
      self as crossterm_event, EnableBracketedPaste, Event as CrosstermEvent, KeyCode, KeyEvent,
      KeyEventKind, KeyModifiers,
    },
    queue,
    terminal::{
      self as crossterm_terminal, BeginSynchronizedUpdate, Clear, ClearType, EndSynchronizedUpdate,
      enable_raw_mode,
    },
  },
  database::Database,
  dimensions::Dimensions,
  directory_display::DirectoryDisplay,
  duration_ext::DurationExt,
  effect::Effect,
  error::Error,
  error_chain::ErrorChain,
  event::Event,
  execution_limit::ExecutionLimit,
  frame::Frame,
  futures_util::{StreamExt, future::BoxFuture},
  history::History,
  history_navigation::HistoryNavigation,
  indoc::formatdoc,
  loader::Loader,
  message::Message,
  message_buffer::MessageBuffer,
  message_draft::MessageDraft,
  message_update::MessageUpdate,
  model::Model,
  model_error::ModelError,
  options::Options,
  patch::Patch,
  process_wrap::tokio::{ChildWrapper, CommandWrap, KillOnDrop},
  provider::Provider,
  provider_sink::ProviderSink,
  ratatui_textarea::{CursorMove, DataCursor, Input, Key, TextArea},
  reasoning_ext::ReasoningExt,
  render_plan::RenderPlan,
  renderer::Renderer,
  request::Request,
  resume_picker::ResumePicker,
  resume_picker_action::ResumePickerAction,
  rig::{
    ProviderError,
    client::EnvError,
    completion::{AssistantContent, CompletionRequest, Message as RigMessage, ToolDefinition},
    message::{
      CallId, Reasoning, ReasoningContent, Sealed, ToolFunction, ToolName, ToolResultContent,
      UserContent,
    },
    providers::{chatgpt::auth::AuthError, registry::RefError},
  },
  run::Run,
  rusqlite::{
    Connection, TransactionBehavior, params,
    types::{FromSql, FromSqlError, FromSqlResult, ValueRef},
  },
  saved_session::SavedSession,
  schema_error::SchemaError,
  schemars::JsonSchema,
  screen::Screen,
  scroll::Scroll,
  selection::Selection,
  serde::{Deserialize, Serialize, de::DeserializeOwned},
  session::Session,
  session_summary::SessionSummary,
  settings::Settings,
  smallvec::SmallVec,
  snafu::{Backtrace, ChainCompat, ErrorCompat, OptionExt as _, ResultExt, Snafu, ensure},
  span::Span,
  state::State,
  std::{
    backtrace::BacktraceStatus,
    borrow::Cow,
    collections::{BTreeMap, VecDeque},
    env,
    fmt::{self, Debug, Display, Formatter},
    fs,
    future::pending,
    io::{self, BufWriter, Stdout, Write},
    iter::once,
    ops::Range,
    path::PathBuf,
    process::{ExitCode, Stdio},
    str::{self, FromStr},
    sync::{Arc, LazyLock, Mutex, OnceLock},
    thread,
    time::{Duration, Instant, SystemTime, SystemTimeError, UNIX_EPOCH},
  },
  str_ext::StrExt,
  strum::{EnumIter, IntoEnumIterator},
  style::Style,
  subcommand::Subcommand,
  tokio::{
    io::{AsyncRead, AsyncReadExt},
    runtime::Runtime,
    sync::{
      mpsc::{self, UnboundedReceiver, UnboundedSender},
      oneshot,
    },
    task,
    time::{MissedTickBehavior, interval, sleep, timeout},
  },
  tool::ToolInvocationKind,
  tool_action_tense::ToolActionTense,
  tool_approval::ToolApproval,
  tool_call::ToolCall,
  tool_executor::ToolExecutor,
  tool_invocation::ToolInvocation,
  tool_outcome::ToolOutcome,
  tool_result::ToolResult,
  transcript::Transcript,
  transcript_block::TranscriptBlock,
  transcript_entry::TranscriptEntry,
  unicode_segmentation::UnicodeSegmentation,
  unicode_width::UnicodeWidthStr,
  user_message_content::UserMessageContent,
  utf8_path_ext::Utf8PathExt,
  write_ext::WriteExt,
};

#[cfg(unix)]
use {process_wrap::tokio::ProcessGroup, std::os::unix::fs::PermissionsExt};

#[cfg(windows)]
use process_wrap::tokio::JobObject;

#[cfg(test)]
macro_rules! assert_matches {
  ($expression:expr, $( $pattern:pat_param )|+ $( if $guard:expr )? $(,)?) => {
    match $expression {
      $( $pattern )|+ $( if $guard )? => {}
      left => panic!(
        "assertion failed: (left ~= right)\n  left: `{:?}`\n right: `{}`",
        left,
        stringify!($($pattern)|+ $(if $guard)?)
      ),
    }
  }
}

#[cfg(test)]
use {serde_json::Value, snafu::IntoError, temptree::temptree, tool::CommandTool};

mod action;
mod agent;
mod agent_activity;
mod agent_event;
mod agent_message;
mod app;
mod approval_policy;
mod approval_request;
mod arguments;
mod changed_range;
mod clipboard;
mod command;
mod command_child;
mod command_executor;
mod component;
mod composer;
mod config;
mod database;
mod dimensions;
mod directory_display;
mod duration_ext;
mod effect;
mod error;
mod error_chain;
mod event;
mod execution_limit;
mod frame;
mod history;
mod history_navigation;
mod loader;
mod message;
mod message_buffer;
mod message_draft;
mod message_update;
mod model;
mod model_error;
mod options;
mod patch;
mod provider;
mod provider_sink;
mod reasoning_ext;
mod render_plan;
mod renderer;
mod request;
mod resume_picker;
mod resume_picker_action;
mod run;
mod saved_session;
mod schema_error;
mod screen;
mod scroll;
mod selection;
mod session;
mod session_summary;
mod settings;
mod span;
mod state;
mod str_ext;
mod style;
mod subcommand;
mod tool;
mod tool_action_tense;
mod tool_approval;
mod tool_call;
mod tool_executor;
mod tool_invocation;
mod tool_outcome;
mod tool_result;
mod transcript;
mod transcript_block;
mod transcript_entry;
mod user_message_content;
mod utf8_path_ext;
mod write_ext;

static FIRST_DRAW_STARTED_AT: OnceLock<Instant> = OnceLock::new();

pub(crate) static SYSTEM_PROMPT: LazyLock<String> =
  LazyLock::new(|| include_str!("../etc/system.md").trim_end().to_string());

type AsyncCommand = tokio::process::Command;
type Result<T = (), E = Error> = std::result::Result<T, E>;

fn main() -> ExitCode {
  let first_draw_started_at = Instant::now();

  if env::var_os("KOTOMORI_DEV").is_some() {
    FIRST_DRAW_STARTED_AT.get_or_init(|| first_draw_started_at);
  }

  let result = Runtime::new()
    .context(error::Runtime)
    .and_then(|runtime| runtime.block_on(Arguments::parse().run()));

  if let Err(error) = result {
    eprintln!("error: {error}");

    for (i, error) in error.iter_chain().skip(1).enumerate() {
      if i == 0 {
        eprintln!();
        eprintln!("because:");
      }

      eprintln!("- {error}");
    }

    if let Some(backtrace) = ErrorCompat::backtrace(&error)
      && backtrace.status() == BacktraceStatus::Captured
    {
      eprintln!("backtrace:");
      eprintln!("{backtrace}");
    }

    return ExitCode::FAILURE;
  }

  ExitCode::SUCCESS
}

fn now() -> Result<u64> {
  Ok(
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .context(error::Clock)?
      .as_secs(),
  )
}
