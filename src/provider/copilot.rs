use {
  super::*,
  ::rig::providers::copilot::{
    Copilot,
    auth::{self, AuthSource, Authenticator},
  },
};

#[derive(Debug)]
struct GithubCopilot {
  authenticator: Authenticator,
  device_code_notifier: DeviceCodeNotifier,
}

impl Provider for GithubCopilot {
  fn stream<'a>(
    &'a self,
    request: Request<'a>,
    sink: &'a ProviderSink,
  ) -> BoxFuture<'a, Result<AgentMessage>> {
    self.device_code_notifier.attach(sink);

    Box::pin(async move {
      let client = Copilot::new("").authenticate(&self.authenticator).await?;

      Rig::build(client.completion(&request.model.name))
        .stream(request, sink)
        .await
    })
  }
}

pub(super) fn build(model: &Model) -> Result<Arc<dyn Provider>> {
  match Copilot::from_env() {
    Ok(client) => return Ok(Rig::build(client.completion(&model.name))),
    Err(EnvError::Variable {
      name: "GITHUB_COPILOT_API_KEY",
      source: env::VarError::NotPresent,
    }) => {}
    Err(error) => return Err(error.into()),
  }

  let source = ["COPILOT_GITHUB_ACCESS_TOKEN", "GITHUB_TOKEN"]
    .iter()
    .find_map(|name| {
      env::var(name).ok().filter(|value| !value.trim().is_empty())
    })
    .map_or(AuthSource::OAuth, AuthSource::GitHubAccessToken);

  let token_dir = auth::default_token_dir();

  let device_code_notifier = DeviceCodeNotifier::new("GitHub Copilot");

  Ok(Arc::new(GithubCopilot {
    authenticator: Authenticator::new(
      source,
      token_dir.as_ref().map(|path| path.join("access-token")),
      token_dir.map(|path| path.join("api-key.json")),
      device_code_notifier.handler(),
      true,
    ),
    device_code_notifier,
  }))
}
