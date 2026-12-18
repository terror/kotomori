use super::*;

#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CommandTool {
  pub(crate) command: String,
  #[schemars(with = "Option<String>")]
  #[serde(skip_serializing_if = "Option::is_none")]
  pub(crate) cwd: Option<Utf8PathBuf>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub(crate) timeout_seconds: Option<u64>,
}

impl Display for CommandTool {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.command)
  }
}

impl ToolCall for CommandTool {
  const DESCRIPTION: &'static str = "Run a command using the system shell and capture stdout, stderr, and exit status. Pipes, redirects, glob expansion, and command chaining are supported.";

  const NAME: &'static str = "command";

  fn action(tense: ToolActionTense) -> &'static str {
    match tense {
      ToolActionTense::Completed => "Ran",
      ToolActionTense::Failed => "Failed running",
      ToolActionTense::Progressive => "Running",
    }
  }

  fn approval(&self) -> ApprovalPolicy {
    ApprovalPolicy::Required
  }

  fn details(&self) -> Vec<(&'static str, String)> {
    self
      .cwd
      .as_ref()
      .map(|cwd| ("cwd", cwd.to_string()))
      .into_iter()
      .chain(
        self
          .timeout_seconds
          .map(|seconds| ("timeout", format!("{seconds}s"))),
      )
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, serde_json::json};

  #[test]
  fn details() {
    assert_eq!(
      CommandTool {
        command: "foo".into(),
        cwd: Some("bar".into()),
        timeout_seconds: Some(60),
      }
      .details(),
      [("cwd", "bar".into()), ("timeout", "60s".into())],
    );
  }

  #[test]
  fn tool_parameters_are_derived_from_type() {
    let tool = ToolInvocationKind::definitions().remove(0);

    assert_eq!(
      tool.parameters,
      json!({
        "type": "object",
        "properties": {
          "command": {"type": "string"},
          "cwd": {"type": ["string", "null"]},
          "timeout_seconds": {
            "format": "uint64",
            "minimum": 0,
            "type": ["integer", "null"],
          },
        },
        "required": ["command"],
        "additionalProperties": false,
      }),
    );
  }
}
