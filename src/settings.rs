use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Settings {
  pub(crate) directory: Utf8PathBuf,
  pub(crate) model: Model,
  pub(crate) prompt: Option<String>,
  pub(crate) yolo: bool,
}

impl Settings {
  pub(crate) fn resolve(options: Options, config: &Config) -> Result<Self> {
    let default = Model::default();

    let provider = config
      .default_provider
      .as_deref()
      .unwrap_or(&default.provider);

    let name = config.default_model.as_deref().unwrap_or(&default.name);

    let model = match options.model {
      Some(model) => model,
      None => Model::new(provider, name)?,
    };

    let directory = match options.directory {
      Some(directory) => directory,
      None => Utf8PathBuf::from_path_buf(env::current_dir().context(error::CurrentDir)?)
        .map_err(|path| error::PathUnicode { path }.build())?,
    };

    let directory = directory
      .canonicalize_utf8()
      .context(error::DirectoryResolve { path: &directory })?;

    ensure! {
      directory.is_dir(),
      error::NotDirectory { path: directory },
    }

    Ok(Self {
      directory,
      model,
      prompt: options.prompt,
      yolo: options.yolo,
    })
  }
}
