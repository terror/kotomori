use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Effect {
  CopyToClipboard(String),
  ForkSession,
  InterruptAgent,
  NewSession,
  RunAgent { messages: Vec<Message>, run_id: u64 },
  SaveSession,
}
