use super::*;

#[derive(Args, Clone, Debug, Eq, PartialEq)]
pub(crate) struct Options {
  #[arg(
    global = true,
    help = "Run in <DIR> instead of the current directory",
    long,
    value_hint = ValueHint::DirPath,
    value_name = "DIR"
  )]
  pub(crate) directory: Option<Utf8PathBuf>,
  #[arg(
    global = true,
    help = "Use <PROVIDER:MODEL> instead of the configured default",
    long,
    value_name = "PROVIDER:MODEL"
  )]
  pub(crate) model: Option<Model>,
  #[arg(
    global = true,
    help = "Prefill the composer with <PROMPT>",
    long,
    short,
    value_name = "PROMPT"
  )]
  pub(crate) prompt: Option<String>,
  #[arg(global = true, help = "Run tools without asking for approval", long)]
  pub(crate) yolo: bool,
}
