use super::*;

#[derive(Debug)]
pub(crate) struct Database {
  connection: Connection,
}

impl Database {
  const MIGRATIONS: &[&str] = &[include_str!("../migrations/0001_initial.sql")];
  const SCHEMA_VERSION: usize = Self::MIGRATIONS.len();

  pub(crate) fn fork_session(&self, session: &Session, now: u64) -> Result<Session> {
    let transaction = self
      .connection
      .unchecked_transaction()
      .context(error::TransactionBegin)?;

    self.save_session(session, now)?;

    let session = Session {
      title: session.title.clone(),
      transcript: Transcript::new(session.transcript.entries.clone()),
      ..Session::new(&session.settings, now)
    };

    let saved = self.save_session(&session, now)?;

    transaction.commit().context(error::TransactionCommit)?;

    Ok(Session {
      id: Some(saved.id),
      title: saved.title,
      ..session
    })
  }

  pub(crate) fn get_sessions(&self, directory: &Path) -> Result<Vec<SessionSummary>> {
    let directory = directory
      .to_str()
      .context(error::DirectoryUnicode { path: directory })?;

    self
      .connection
      .prepare(
        "SELECT id, updated_at, directory, model, title
         FROM sessions
         WHERE directory = ?1
         ORDER BY updated_at DESC, id DESC",
      )
      .and_then(|mut statement| {
        statement
          .query_map([directory], |row| {
            Ok(SessionSummary {
              directory: row.get::<_, String>(2)?.into(),
              id: row.get(0)?,
              model: row.get(3)?,
              title: row.get(4)?,
              updated_at: row.get(1)?,
            })
          })?
          .collect()
      })
      .context(error::SessionsList)
  }

  pub(crate) fn load_session(&self, id: i64, settings: &Settings) -> Result<Session> {
    self
      .connection
      .query_row(
        "SELECT id, created_at, updated_at, directory, model, title, entries
         FROM sessions
         WHERE id = ?1",
        [id],
        |row| {
          Ok(Session {
            created_at: row.get(1)?,
            id: Some(row.get(0)?),
            settings: Settings {
              directory: row.get::<_, String>(3)?.into(),
              model: row.get(4)?,
              ..settings.clone()
            },
            title: row.get(5)?,
            transcript: serde_json::from_str(&row.get::<_, String>(6)?)
              .map(Transcript::new)
              .map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                  6,
                  rusqlite::types::Type::Text,
                  Box::new(error),
                )
              })?,
            updated_at: row.get(2)?,
          })
        },
      )
      .context(error::SessionLoad { id })
  }

  pub(crate) fn new(path: &Path) -> Result<Self> {
    let directory = path.parent().context(error::DatabaseParent { path })?;

    fs::create_dir_all(directory).context(error::StateDirectory { path: directory })?;

    Self::try_from(path)
  }

  pub(crate) fn save_session(&self, session: &Session, updated_at: u64) -> Result<SavedSession> {
    let directory = session
      .settings
      .directory
      .to_str()
      .context(error::DirectoryUnicode {
        path: &session.settings.directory,
      })?;

    let entries =
      serde_json::to_string(&session.transcript.entries).context(error::TranscriptSerialize)?;

    let title = session.title.clone().or_else(|| session.generate_title());

    let id = if let Some(id) = session.id {
      let updated = self
        .connection
        .execute(
          "UPDATE sessions SET
             updated_at = ?1,
             directory = ?2,
             model = ?3,
             title = ?4,
             entries = ?5
           WHERE id = ?6",
          params![
            updated_at,
            directory,
            session.settings.model.to_string(),
            title,
            entries,
            id,
          ],
        )
        .context(error::SessionUpdate { id })?;

      ensure! {
        updated != 0,
        error::SessionMissing { id },
      }

      id
    } else {
      self
        .connection
        .query_row(
          "INSERT INTO sessions (
             created_at, updated_at, directory, model, title, entries
           ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
           RETURNING id",
          params![
            session.created_at,
            updated_at,
            directory,
            session.settings.model.to_string(),
            title,
            entries,
          ],
          |row| row.get(0),
        )
        .context(error::SessionInsert)?
    };

    Ok(SavedSession {
      id,
      title,
      updated_at,
    })
  }
}

impl TryFrom<Connection> for Database {
  type Error = SchemaError;

  fn try_from(mut connection: Connection) -> Result<Self, Self::Error> {
    connection.busy_timeout(Duration::from_secs(5))?;
    connection.pragma_update(None, "journal_mode", "WAL")?;

    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;

    let version = transaction.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))?;

    let unsupported = schema_error::UnsupportedVersion {
      expected: Self::SCHEMA_VERSION,
      version,
    };

    let version = usize::try_from(version)
      .ok()
      .filter(|version| *version <= Self::SCHEMA_VERSION)
      .context(unsupported)?;

    for (version, migration) in Self::MIGRATIONS.iter().enumerate().skip(version) {
      let version = version + 1;

      transaction
        .execute_batch(migration)
        .context(schema_error::Migration { version })?;

      transaction.pragma_update(None, "user_version", version)?;
    }

    transaction.commit()?;

    Ok(Self { connection })
  }
}

impl TryFrom<&Path> for Database {
  type Error = Error;

  fn try_from(path: &Path) -> Result<Self> {
    #[cfg(unix)]
    {
      let directory = path.parent().context(error::DatabaseParent { path })?;

      fs::set_permissions(directory, fs::Permissions::from_mode(0o700))
        .context(error::DatabasePermissions { path: directory })?;
    }

    let database = Connection::open(path)
      .map_err(SchemaError::from)
      .and_then(Self::try_from)
      .context(error::DatabaseOpen { path })?;

    #[cfg(unix)]
    {
      fs::set_permissions(path, fs::Permissions::from_mode(0o600))
        .context(error::DatabasePermissions { path })?;
    }

    Ok(database)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn save_session_rejects_out_of_range_timestamps() {
    let database = Database::try_from(Connection::open_in_memory().unwrap()).unwrap();

    let timestamp = u64::try_from(i64::MAX).unwrap() + 1;

    for (id, created_at, updated_at) in [
      (None, timestamp, 0),
      (None, 0, timestamp),
      (Some(1), 0, timestamp),
    ] {
      let session = Session {
        created_at,
        id,
        settings: Settings {
          directory: "foo".into(),
          model: "mock:foo".parse().unwrap(),
          prompt: None,
          yolo: false,
        },
        title: None,
        transcript: Transcript::default(),
        updated_at,
      };

      assert_matches!(
        database.save_session(&session, updated_at).unwrap_err(),
        Error::SessionInsert {
          source: rusqlite::Error::ToSqlConversionFailure(error),
          ..
        } | Error::SessionUpdate {
          source: rusqlite::Error::ToSqlConversionFailure(error),
          ..
        } if error.is::<std::num::TryFromIntError>(),
      );

      assert_eq!(session.id, id);
    }
  }

  #[test]
  fn save_session_round_trips() {
    let database = Database::try_from(Connection::open_in_memory().unwrap()).unwrap();

    let timestamp = u64::try_from(i64::MAX).unwrap();

    let session = Session {
      created_at: timestamp,
      id: None,
      settings: Settings {
        directory: "foo".into(),
        model: "mock:foo".parse().unwrap(),
        prompt: Some("bar".into()),
        yolo: true,
      },
      title: None,
      transcript: Transcript::default(),
      updated_at: 0,
    };

    assert_eq!(
      database.save_session(&session, 0).unwrap(),
      SavedSession {
        id: 1,
        title: None,
        updated_at: 0,
      },
    );

    assert_eq!(
      database
        .load_session(1, &session.settings)
        .unwrap()
        .settings,
      session.settings,
    );

    let session = Session {
      id: Some(1),
      settings: Settings {
        model: "mock:bar".parse().unwrap(),
        ..session.settings
      },
      transcript: Transcript::new(vec![TranscriptEntry::Message(Message::User(vec![
        UserMessageContent::Text("foo".into()),
      ]))]),
      ..session
    };

    assert_eq!(
      database.save_session(&session, timestamp).unwrap(),
      SavedSession {
        id: 1,
        title: Some("foo".into()),
        updated_at: timestamp,
      },
    );

    let settings = Settings {
      directory: "bar".into(),
      model: "mock:baz".parse().unwrap(),
      prompt: Some("qux".into()),
      yolo: false,
    };

    let loaded = database.load_session(1, &settings).unwrap();

    assert_eq!(
      loaded.settings,
      Settings {
        directory: "foo".into(),
        model: "mock:bar".parse().unwrap(),
        ..settings.clone()
      },
    );

    assert_eq!(
      (loaded.created_at, loaded.updated_at),
      (timestamp, timestamp),
    );

    assert_eq!(
      database.get_sessions(Path::new("foo")).unwrap(),
      [SessionSummary {
        directory: "foo".into(),
        id: 1,
        model: "mock:bar".parse().unwrap(),
        title: Some("foo".into()),
        updated_at: timestamp,
      }],
    );
  }

  #[test]
  fn session_reads_reject_invalid_models() {
    let database = Database::try_from(Connection::open_in_memory().unwrap()).unwrap();

    let settings = Settings {
      directory: "foo".into(),
      model: "mock:foo".parse().unwrap(),
      prompt: None,
      yolo: false,
    };

    database
      .connection
      .execute(
        "INSERT INTO sessions (
           created_at, updated_at, directory, model, entries
         ) VALUES (0, 0, ?1, 'foo', '[]')",
        ["foo"],
      )
      .unwrap();

    assert_eq!(
      ErrorChain(&database.load_session(1, &settings).unwrap_err()).to_string(),
      "failed to load session `1`: Conversion error from type Text at index: 4, model must be PROVIDER:MODEL: model must be PROVIDER:MODEL",
    );

    assert_eq!(
      ErrorChain(&database.get_sessions(Path::new("foo")).unwrap_err()).to_string(),
      "failed to list sessions: Conversion error from type Text at index: 3, model must be PROVIDER:MODEL: model must be PROVIDER:MODEL",
    );
  }

  #[test]
  fn session_reads_reject_negative_timestamps() {
    let settings = Settings {
      directory: "foo".into(),
      model: "mock:foo".parse().unwrap(),
      prompt: None,
      yolo: false,
    };

    for (created_at, updated_at, index) in [(-1, 0, 1), (0, -1, 2)] {
      let database = Database::try_from(Connection::open_in_memory().unwrap()).unwrap();

      database
        .connection
        .pragma_update(None, "ignore_check_constraints", true)
        .unwrap();

      database
        .connection
        .execute(
          "INSERT INTO sessions (
             created_at, updated_at, directory, model, entries
           ) VALUES (?1, ?2, ?3, 'mock:foo', '[]')",
          params![created_at, updated_at, "foo"],
        )
        .unwrap();

      assert_eq!(
        ErrorChain(&database.load_session(1, &settings).unwrap_err()).to_string(),
        format!("failed to load session `1`: Integer -1 out of range at index {index}"),
      );

      if updated_at < 0 {
        assert_eq!(
          ErrorChain(&database.get_sessions(Path::new("foo")).unwrap_err()).to_string(),
          "failed to list sessions: Integer -1 out of range at index 1",
        );
      }
    }
  }
}
