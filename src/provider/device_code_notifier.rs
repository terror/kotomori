use {
  super::*,
  ::rig::providers::chatgpt::auth::{DeviceCodeHandler, DeviceCodePrompt},
};

#[derive(Clone, Debug)]
pub(super) struct DeviceCodeNotifier {
  provider: &'static str,
  sink: Arc<Mutex<Option<ProviderSink>>>,
}

impl DeviceCodeNotifier {
  pub(super) fn attach(&self, sink: &ProviderSink) {
    *self.sink.lock().unwrap() = Some(sink.clone());
  }

  pub(super) fn handler(&self) -> DeviceCodeHandler {
    let notifier = self.clone();
    DeviceCodeHandler::new(move |prompt| notifier.notify(&prompt))
  }

  pub(super) fn new(provider: &'static str) -> Self {
    Self {
      provider,
      sink: Arc::default(),
    }
  }

  fn notify(&self, prompt: &DeviceCodePrompt) {
    if let Some(sink) = self.sink.lock().unwrap().as_ref() {
      let _ = sink.notice(format!(
        "Sign in with {}: visit {} and enter code {}.",
        self.provider, prompt.verification_uri, prompt.user_code,
      ));
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn notify() {
    let notifier = DeviceCodeNotifier::new("foo");

    let prompt = DeviceCodePrompt {
      verification_uri: "bar".into(),
      user_code: "baz".into(),
    };

    let (event_sender, mut events) = mpsc::unbounded_channel();

    notifier.notify(&prompt);

    notifier.attach(&ProviderSink {
      event_sender,
      run_id: 1,
    });

    notifier.notify(&prompt);

    assert_eq!(
      events.try_recv(),
      Ok(Event::Agent {
        event: AgentEvent::Notice(
          "Sign in with foo: visit bar and enter code baz.".into()
        ),
        run_id: 1,
      })
    );

    assert_eq!(events.try_recv(), Err(mpsc::error::TryRecvError::Empty));
  }
}
