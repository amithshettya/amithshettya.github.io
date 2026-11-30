use serde::{Deserialize, Serialize};
use worker::{
    durable_object, Date, DurableObject, Env, Method, Request, Response, Result, SqlStorage,
    SqlStorageValue, State,
};

use crate::tools::model::{
    LeetcodeState, ProblemProgress, ProgressUpdate, RewardChange, RewardLedgerEntry, RewireState,
    SettingsUpdate,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub text: String,
    pub created_at: i64,
}

#[derive(Debug, Deserialize)]
pub struct NewNote {
    pub text: String,
}

#[derive(Debug, Deserialize)]
struct ValueRow {
    value: String,
}

#[derive(Debug, Deserialize)]
struct MinutesRow {
    minutes: i64,
}

/// One durable object per user. Local development uses a single `dev:local`
/// identity; production will key this by the Google `sub`.
#[durable_object(fetch)]
pub struct UserStore {
    state: State,
}

impl UserStore {
    fn init_schema(&self) {
        let sql = self.state.storage().sql();
        let statements = [
            (
                "notes",
                "CREATE TABLE IF NOT EXISTS notes (
                    id TEXT PRIMARY KEY,
                    text TEXT NOT NULL,
                    created_at INTEGER NOT NULL
                )",
            ),
            (
                "leetcode_progress",
                "CREATE TABLE IF NOT EXISTS leetcode_progress (
                    problem_id INTEGER PRIMARY KEY,
                    solved_on TEXT,
                    revised_on TEXT,
                    updated_at INTEGER NOT NULL
                )",
            ),
            (
                "settings",
                "CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                )",
            ),
            (
                "rewire_ledger",
                "CREATE TABLE IF NOT EXISTS rewire_ledger (
                    id TEXT PRIMARY KEY,
                    minutes INTEGER NOT NULL,
                    kind TEXT NOT NULL,
                    reason TEXT NOT NULL,
                    created_at INTEGER NOT NULL,
                    session_id TEXT
                )",
            ),
        ];

        for (label, statement) in statements {
            if let Err(error) = sql.exec(statement, None) {
                worker::console_error!("failed to initialize {label} table: {error}");
            }
        }

        // Upgrade local/e earlier databases that predate session deduplication.
        let _ = sql.exec("ALTER TABLE rewire_ledger ADD COLUMN session_id TEXT", None);
        let _ = sql.exec(
            "CREATE UNIQUE INDEX IF NOT EXISTS rewire_ledger_session
             ON rewire_ledger(session_id)
             WHERE session_id IS NOT NULL",
            None,
        );
    }

    fn target_rating(sql: &SqlStorage) -> u32 {
        sql.exec(
            "SELECT value FROM settings WHERE key = 'target_rating'",
            None,
        )
        .ok()
        .and_then(|cursor| cursor.to_array::<ValueRow>().ok())
        .and_then(|rows| rows.into_iter().next())
        .and_then(|row| row.value.parse::<u32>().ok())
        .unwrap_or(1500)
    }

    fn leetcode_state(sql: &SqlStorage) -> Result<Response> {
        let progress: Vec<ProblemProgress> = sql
            .exec(
                "SELECT problem_id, solved_on, revised_on
                 FROM leetcode_progress
                 ORDER BY problem_id ASC",
                None,
            )?
            .to_array()?;

        Response::from_json(&LeetcodeState {
            target_rating: Self::target_rating(sql),
            progress,
        })
    }

    fn rewire_state(sql: &SqlStorage) -> Result<Response> {
        let balance = sql
            .exec(
                "SELECT COALESCE(SUM(CASE WHEN kind = 'earn' THEN minutes ELSE -minutes END), 0)
                        AS minutes
                 FROM rewire_ledger",
                None,
            )?
            .to_array::<MinutesRow>()?
            .into_iter()
            .next()
            .map(|row| row.minutes)
            .unwrap_or(0);

        let entries: Vec<RewardLedgerEntry> = sql
            .exec(
                "SELECT id, minutes, kind, reason, created_at
                 FROM rewire_ledger
                 ORDER BY created_at DESC
                 LIMIT 50",
                None,
            )?
            .to_array()?;

        Response::from_json(&RewireState { balance, entries })
    }

}

impl DurableObject for UserStore {
    fn new(state: State, _env: Env) -> Self {
        let store = Self { state };
        store.init_schema();
        store
    }

    async fn fetch(&self, mut req: Request) -> Result<Response> {
        let method = req.method();
        let path = req.path();
        let sql = self.state.storage().sql();

        match (method, path.as_str()) {
            (Method::Get, "/notes") => {
                let notes: Vec<Note> = sql
                    .exec(
                        "SELECT id, text, created_at FROM notes
                         ORDER BY created_at DESC, id DESC",
                        None,
                    )?
                    .to_array()?;
                Response::from_json(&notes)
            }
            (Method::Post, "/notes") => {
                let body: NewNote = req.json().await?;
                let text = body.text.trim().to_string();

                if text.is_empty() {
                    return Response::error("note text is required", 400);
                }
                if text.chars().count() > 500 {
                    return Response::error("note text must be 500 characters or less", 400);
                }

                let note = Note {
                    id: uuid::Uuid::new_v4().to_string(),
                    text,
                    created_at: Date::now().as_millis() as i64,
                };

                sql.exec(
                    "INSERT INTO notes (id, text, created_at) VALUES (?, ?, ?)",
                    vec![
                        SqlStorageValue::String(note.id.clone()),
                        SqlStorageValue::String(note.text.clone()),
                        SqlStorageValue::Integer(note.created_at),
                    ],
                )?;

                Response::from_json(&note)
            }
            (Method::Delete, path) if path.starts_with("/notes/") => {
                let id = &path["/notes/".len()..];
                sql.exec(
                    "DELETE FROM notes WHERE id = ?",
                    vec![SqlStorageValue::String(id.to_string())],
                )?;
                Response::ok("ok")
            }
            (Method::Get, "/leetcode") => Self::leetcode_state(&sql),
            (Method::Put, "/leetcode/settings") => {
                let body: SettingsUpdate = req.json().await?;

                if !(500..=4000).contains(&body.target_rating) {
                    return Response::error("target rating must be between 500 and 4000", 400);
                }

                sql.exec(
                    "INSERT INTO settings (key, value) VALUES ('target_rating', ?)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    vec![SqlStorageValue::String(body.target_rating.to_string())],
                )?;

                Response::from_json(&body)
            }
            (Method::Patch, path) if path.starts_with("/leetcode/progress/") => {
                let id = match path["/leetcode/progress/".len()..].parse::<u32>() {
                    Ok(id) => id,
                    Err(_) => return Response::error("invalid problem id", 400),
                };
                let body: ProgressUpdate = req.json().await?;

                if !valid_date(&body.solved_on) || !valid_date(&body.revised_on) {
                    return Response::error("dates must use YYYY-MM-DD", 400);
                }

                if body.solved_on.is_none() && body.revised_on.is_none() {
                    sql.exec(
                        "DELETE FROM leetcode_progress WHERE problem_id = ?",
                        vec![SqlStorageValue::Integer(id as i64)],
                    )?;
                    return Response::from_json(&Option::<ProblemProgress>::None);
                }

                sql.exec(
                    "INSERT INTO leetcode_progress
                        (problem_id, solved_on, revised_on, updated_at)
                     VALUES (?, ?, ?, ?)
                     ON CONFLICT(problem_id) DO UPDATE SET
                        solved_on = excluded.solved_on,
                        revised_on = excluded.revised_on,
                        updated_at = excluded.updated_at",
                    vec![
                        SqlStorageValue::Integer(id as i64),
                        nullable(&body.solved_on),
                        nullable(&body.revised_on),
                        SqlStorageValue::Integer(Date::now().as_millis() as i64),
                    ],
                )?;

                Response::from_json(&ProblemProgress {
                    problem_id: id,
                    solved_on: body.solved_on,
                    revised_on: body.revised_on,
                })
            }
            (Method::Delete, path) if path.starts_with("/leetcode/progress/") => {
                let id = match path["/leetcode/progress/".len()..].parse::<u32>() {
                    Ok(id) => id,
                    Err(_) => return Response::error("invalid problem id", 400),
                };
                sql.exec(
                    "DELETE FROM leetcode_progress WHERE problem_id = ?",
                    vec![SqlStorageValue::Integer(id as i64)],
                )?;
                Response::ok("ok")
            }
            (Method::Get, "/rewire") => Self::rewire_state(&sql),
            (Method::Post, "/rewire/earn") | (Method::Post, "/rewire/spend") => {
                let kind = if path == "/rewire/earn" {
                    "earn"
                } else {
                    "spend"
                };
                let body: RewardChange = req.json().await?;

                if !(1..=1440).contains(&body.minutes) {
                    return Response::error("minutes must be between 1 and 1440", 400);
                }

                let reason = body
                    .reason
                    .and_then(|reason| {
                        let reason = reason.trim().to_string();
                        (!reason.is_empty()).then_some(reason)
                    })
                    .unwrap_or_else(|| {
                        if kind == "earn" {
                            "Focus timer reward".to_string()
                        } else {
                            "Reward timer used".to_string()
                        }
                    });

                sql.exec(
                    "INSERT OR IGNORE INTO rewire_ledger
                        (id, minutes, kind, reason, created_at, session_id)
                     VALUES (?, ?, ?, ?, ?, ?)",
                    vec![
                        SqlStorageValue::String(uuid::Uuid::new_v4().to_string()),
                        SqlStorageValue::Integer(body.minutes as i64),
                        SqlStorageValue::String(kind.to_string()),
                        SqlStorageValue::String(reason),
                        SqlStorageValue::Integer(Date::now().as_millis() as i64),
                        nullable(&body.session_id),
                    ],
                )?;

                Self::rewire_state(&sql)
            }
            _ => Response::error("not found", 404),
        }
    }
}

fn nullable(value: &Option<String>) -> SqlStorageValue {
    match value {
        Some(value) => SqlStorageValue::String(value.clone()),
        None => SqlStorageValue::Null,
    }
}

fn valid_date(value: &Option<String>) -> bool {
    let Some(value) = value else {
        return true;
    };

    if !value.is_ascii() {
        return false;
    }

    let bytes = value.as_bytes();
    if bytes.len() != 10 && bytes.len() != 16 {
        return false;
    }
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !value.get(..10).is_some_and(|date| {
        date.chars()
            .enumerate()
            .all(|(index, character)| {
                (index == 4 || index == 7) || character.is_ascii_digit()
            })
    }) {
        return false;
    }

    if bytes.len() == 16 {
        if bytes[10] != b' ' && bytes[10] != b'T' {
            return false;
        }
        if bytes[13] != b':' {
            return false;
        }
        if !value.get(11..16).is_some_and(|time| {
            time.chars()
                .enumerate()
                .all(|(index, character)| index == 2 || character.is_ascii_digit())
        }) {
            return false;
        }
    }

    true
}
