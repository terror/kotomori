use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum AgentEvent {
  Done,
  Error(String),
  Message(Message),
  Notice(String),
  ToolApprovalRequest(ApprovalRequest),
  Update(MessageUpdate),
}
