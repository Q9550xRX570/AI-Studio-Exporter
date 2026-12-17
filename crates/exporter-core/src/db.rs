use crate::error::{ExporterError, Result};
use crate::mapping::{MappedTurnVm, UiMode, map_turn_for_mode};
use crate::schema::{NormalizedConversation, NormalizedRunSettings, NormalizedTurn, TurnRole};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportItemOutcome {
    Imported(String),
    Duplicate,
    Ignored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortOrder {
    Recent,
    Name,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub conversations: Vec<ConversationListItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationListItem {
    pub id: String,
    pub project_id: Option<String>,
    pub title: String,
    pub model_id: Option<String>,
    pub total_tokens: Option<u64>,
    pub turn_count: u32,
    pub updated_at: Option<String>,
    pub imported_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidebarSnapshot {
    pub projects: Vec<ProjectSummary>,
    pub ungrouped_conversations: Vec<ConversationListItem>,
    pub total_conversations: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnRailTick {
    pub turn_index: u32,
    pub role: TurnRole,
    pub estimated_height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationMeta {
    pub id: String,
    pub project_id: Option<String>,
    pub title: String,
    pub model_id: Option<String>,
    pub model_display_name: Option<String>,
    pub total_tokens: Option<u64>,
    pub turn_count: u32,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub system_instruction: Option<String>,
    pub run_settings: Option<NormalizedRunSettings>,
    pub rail_ticks: Vec<TurnRailTick>,
}

pub struct LibraryDb {
    conn: Connection,
}

impl LibraryDb {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        let mut db = Self { conn };
        db.init_pragmas_and_schema()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let mut db = Self { conn };
        db.init_pragmas_and_schema()?;
        Ok(db)
    }

    pub(crate) fn conn(&self) -> &Connection {
        &self.conn
    }

    fn init_pragmas_and_schema(&mut self) -> Result<()> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;
            PRAGMA temp_store = MEMORY;
            PRAGMA cache_size = -16000;

            CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS conversations (
                id TEXT PRIMARY KEY,
                sha256 TEXT NOT NULL UNIQUE,
                project_id TEXT REFERENCES projects(id) ON DELETE SET NULL,
                title TEXT NOT NULL,
                source_filename TEXT,
                model_id TEXT,
                total_tokens INTEGER,
                turn_count INTEGER NOT NULL,
                created_at TEXT,
                updated_at TEXT,
                imported_at TEXT NOT NULL,
                system_instruction TEXT,
                run_settings_json TEXT,
                raw_json_zstd BLOB NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_conversations_project ON conversations(project_id);
            CREATE INDEX IF NOT EXISTS idx_conversations_updated ON conversations(updated_at DESC, imported_at DESC);

            CREATE TABLE IF NOT EXISTS turns (
                conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
                turn_index INTEGER NOT NULL,
                role TEXT NOT NULL,
                payload_json TEXT NOT NULL,
                plain_text TEXT NOT NULL,
                token_count INTEGER,
                timestamp TEXT,
                estimated_height INTEGER NOT NULL,
                PRIMARY KEY (conversation_id, turn_index)
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS turns_fts USING fts5(
                conversation_id UNINDEXED,
                turn_index UNINDEXED,
                title,
                plain_text,
                tokenize = 'unicode61 remove_diacritics 2'
            );

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            ",
        )?;
        self.migrate_user_version()?;
        Ok(())
    }

    /// Automatic schema/data repair migration.
    /// Version 0 -> 1: Re-parses every stored conversation from lossless `raw_json_zstd`
    /// so previously split SSE `parts[]` turns, FTS5 rows, and `run_settings_json` are
    /// atomically repaired without requiring re-import.
    fn migrate_user_version(&mut self) -> Result<()> {
        let user_version: i64 = self
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if user_version >= 1 {
            return Ok(());
        }

        let rows: Vec<(String, String, Option<String>, Vec<u8>)> = {
            let mut stmt = self.conn.prepare(
                "SELECT id, title, source_filename, raw_json_zstd FROM conversations",
            )?;
            let mapped = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Vec<u8>>(3)?,
                ))
            })?;
            mapped.collect::<std::result::Result<Vec<_>, _>>()?
        };

        let tx = self.conn.transaction()?;
        if !rows.is_empty() {
            let mut update_conv = tx.prepare(
                "UPDATE conversations
                 SET model_id = ?1,
                     total_tokens = ?2,
                     turn_count = ?3,
                     created_at = ?4,
                     updated_at = ?5,
                     system_instruction = ?6,
                     run_settings_json = ?7
                 WHERE id = ?8",
            )?;
            let mut delete_turns = tx.prepare("DELETE FROM turns WHERE conversation_id = ?1")?;
            let mut delete_fts = tx.prepare("DELETE FROM turns_fts WHERE conversation_id = ?1")?;
            let mut insert_turn = tx.prepare(
                "INSERT INTO turns (
                    conversation_id, turn_index, role, payload_json, plain_text,
                    token_count, timestamp, estimated_height
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            let mut insert_fts = tx.prepare(
                "INSERT INTO turns_fts (conversation_id, turn_index, title, plain_text)
                 VALUES (?1, ?2, ?3, ?4)",
            )?;

            for (id, existing_title, source_filename, compressed) in rows {
                let raw_json = zstd::stream::decode_all(compressed.as_slice())?;
                let conv = crate::schema::parse_ai_studio_backup(
                    &raw_json,
                    source_filename.as_deref(),
                )?;
                let run_settings_json = conv
                    .run_settings
                    .as_ref()
                    .map(serde_json::to_string)
                    .transpose()?;

                update_conv.execute(params![
                    conv.model_id,
                    conv.total_tokens.map(|v| v as i64),
                    conv.turns.len() as i64,
                    conv.created_at,
                    conv.updated_at,
                    conv.system_instruction,
                    run_settings_json,
                    id,
                ])?;
                delete_turns.execute(params![id])?;
                delete_fts.execute(params![id])?;

                for turn in &conv.turns {
                    let role_str = match turn.role {
                        TurnRole::User => "user",
                        TurnRole::Model => "model",
                    };
                    let payload_json = serde_json::to_string(turn)?;
                    let plain = turn.searchable_text();
                    insert_turn.execute(params![
                        id,
                        turn.turn_index as i64,
                        role_str,
                        payload_json,
                        plain,
                        turn.token_count.map(|v| v as i64),
                        turn.timestamp,
                        turn.estimated_height as i64
                    ])?;
                    insert_fts.execute(params![
                        id,
                        turn.turn_index as i64,
                        existing_title,
                        plain
                    ])?;
                }
                if conv.turns.is_empty() {
                    insert_fts.execute(params![id, 0i64, existing_title, ""])?;
                }
            }
        }
        tx.execute_batch("PRAGMA user_version = 1;")?;
        tx.commit()?;
        Ok(())
    }

    pub fn insert_conversation(
        &mut self,
        conv: &NormalizedConversation,
        raw_json: &[u8],
        project_id: Option<&str>,
    ) -> Result<ImportItemOutcome> {
        let existing: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM conversations WHERE sha256 = ?1",
                params![conv.sha256],
                |row| row.get(0),
            )
            .optional()?;
        if existing.is_some() {
            return Ok(ImportItemOutcome::Duplicate);
        }

        let id = Uuid::new_v4().to_string();
        let imported_at = Utc::now().to_rfc3339();
        let run_settings_json = conv
            .run_settings
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;
        let compressed = zstd::stream::encode_all(raw_json, 3)?;

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO conversations (
                id, sha256, project_id, title, source_filename, model_id,
                total_tokens, turn_count, created_at, updated_at, imported_at,
                system_instruction, run_settings_json, raw_json_zstd
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                id,
                conv.sha256,
                project_id,
                conv.title,
                conv.source_filename,
                conv.model_id,
                conv.total_tokens.map(|v| v as i64),
                conv.turns.len() as i64,
                conv.created_at,
                conv.updated_at,
                imported_at,
                conv.system_instruction,
                run_settings_json,
                compressed
            ],
        )?;

        {
            let mut insert_turn = tx.prepare(
                "INSERT INTO turns (
                    conversation_id, turn_index, role, payload_json, plain_text,
                    token_count, timestamp, estimated_height
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            let mut insert_fts = tx.prepare(
                "INSERT INTO turns_fts (conversation_id, turn_index, title, plain_text)
                 VALUES (?1, ?2, ?3, ?4)",
            )?;

            for turn in &conv.turns {
                let role_str = match turn.role {
                    TurnRole::User => "user",
                    TurnRole::Model => "model",
                };
                let payload_json = serde_json::to_string(turn)?;
                let plain = turn.searchable_text();
                insert_turn.execute(params![
                    id,
                    turn.turn_index as i64,
                    role_str,
                    payload_json,
                    plain,
                    turn.token_count.map(|v| v as i64),
                    turn.timestamp,
                    turn.estimated_height as i64
                ])?;
                insert_fts.execute(params![id, turn.turn_index as i64, conv.title, plain])?;
            }
            // Index title even if conversation has 0 turns
            if conv.turns.is_empty() {
                insert_fts.execute(params![id, 0i64, conv.title, ""])?;
            }
        }

        tx.commit()?;
        Ok(ImportItemOutcome::Imported(id))
    }

    pub fn list_sidebar(&self, sort: SortOrder) -> Result<SidebarSnapshot> {
        let project_order = match sort {
            SortOrder::Recent => "created_at DESC, name COLLATE NOCASE ASC",
            SortOrder::Name => "name COLLATE NOCASE ASC",
        };
        let conv_order = match sort {
            SortOrder::Recent => "COALESCE(updated_at, imported_at) DESC, title COLLATE NOCASE ASC",
            SortOrder::Name => "title COLLATE NOCASE ASC",
        };

        let mut projects: Vec<ProjectSummary> = Vec::new();
        {
            let sql = format!("SELECT id, name, created_at FROM projects ORDER BY {project_order}");
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map([], |row| {
                Ok(ProjectSummary {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    conversations: Vec::new(),
                })
            })?;
            for r in rows {
                projects.push(r?);
            }
        }

        let mut project_idx: HashMap<String, usize> = projects
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id.clone(), i))
            .collect();

        let mut ungrouped = Vec::new();
        let mut total = 0usize;
        {
            let sql = format!(
                "SELECT id, project_id, title, model_id, total_tokens, turn_count, updated_at, imported_at
                 FROM conversations ORDER BY {conv_order}"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map([], |row| {
                let total_tokens: Option<i64> = row.get(4)?;
                Ok(ConversationListItem {
                    id: row.get(0)?,
                    project_id: row.get(1)?,
                    title: row.get(2)?,
                    model_id: row.get(3)?,
                    total_tokens: total_tokens.map(|v| v as u64),
                    turn_count: row.get::<_, i64>(5)? as u32,
                    updated_at: row.get(6)?,
                    imported_at: row.get(7)?,
                })
            })?;
            for r in rows {
                let item = r?;
                total += 1;
                if let Some(ref pid) = item.project_id {
                    if let Some(&idx) = project_idx.get(pid) {
                        projects[idx].conversations.push(item);
                        continue;
                    }
                }
                ungrouped.push(item);
            }
        }
        let _ = &mut project_idx;

        Ok(SidebarSnapshot {
            projects,
            ungrouped_conversations: ungrouped,
            total_conversations: total,
        })
    }

    pub fn get_conversation_meta(&self, conv_id: &str) -> Result<ConversationMeta> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, title, model_id, total_tokens, turn_count,
                    created_at, updated_at, system_instruction, run_settings_json
             FROM conversations WHERE id = ?1",
        )?;
        let row = stmt
            .query_row(params![conv_id], |r| {
                let total_tokens: Option<i64> = r.get(4)?;
                let rs_json: Option<String> = r.get(9)?;
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    total_tokens.map(|v| v as u64),
                    r.get::<_, i64>(5)? as u32,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                    rs_json,
                ))
            })
            .optional()?
            .ok_or_else(|| ExporterError::NotFound(format!("Conversation {conv_id}")))?;

        let mut run_settings: Option<NormalizedRunSettings> = row
            .9
            .as_deref()
            .map(serde_json::from_str)
            .transpose()?;
        if let Some(ref mut rs) = run_settings {
            if rs.model_display_name.is_none() {
                rs.model_display_name = rs
                    .model
                    .as_deref()
                    .map(crate::models::display_name_for_model)
                    .filter(|s| !s.is_empty());
            }
        }
        let model_display_name = row
            .3
            .as_deref()
            .map(crate::models::display_name_for_model)
            .filter(|s| !s.is_empty());

        let mut rail_stmt = self.conn.prepare(
            "SELECT turn_index, role, estimated_height
             FROM turns WHERE conversation_id = ?1 ORDER BY turn_index ASC",
        )?;
        let rail_ticks = rail_stmt
            .query_map(params![conv_id], |r| {
                let role_str: String = r.get(1)?;
                let role = if role_str == "user" {
                    TurnRole::User
                } else {
                    TurnRole::Model
                };
                Ok(TurnRailTick {
                    turn_index: r.get::<_, i64>(0)? as u32,
                    role,
                    estimated_height: r.get::<_, i64>(2)? as u32,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(ConversationMeta {
            id: row.0,
            project_id: row.1,
            title: row.2,
            model_id: row.3,
            model_display_name,
            total_tokens: row.4,
            turn_count: row.5,
            created_at: row.6,
            updated_at: row.7,
            system_instruction: row.8,
            run_settings,
            rail_ticks,
        })
    }

    /// Paginated turn window fetch for smooth Virtual Scroll — never moves the whole conversation over IPC.
    pub fn get_turn_window(
        &self,
        conv_id: &str,
        mode: UiMode,
        start_turn: u32,
        limit: u32,
    ) -> Result<Vec<MappedTurnVm>> {
        let clamped_limit = limit.clamp(1, 100);
        let end_exclusive = start_turn.saturating_add(clamped_limit);
        let mut stmt = self.conn.prepare(
            "SELECT payload_json FROM turns
             WHERE conversation_id = ?1 AND turn_index >= ?2 AND turn_index < ?3
             ORDER BY turn_index ASC",
        )?;
        let rows = stmt.query_map(
            params![conv_id, start_turn as i64, end_exclusive as i64],
            |r| r.get::<_, String>(0),
        )?;

        let mut out = Vec::with_capacity(clamped_limit as usize);
        for row in rows {
            let json = row?;
            let turn: NormalizedTurn = serde_json::from_str(&json)?;
            out.push(map_turn_for_mode(&turn, mode));
        }
        Ok(out)
    }

    pub fn get_turn_markdown(
        &self,
        conv_id: &str,
        turn_index: u32,
        include_thoughts: bool,
    ) -> Result<String> {
        let json: String = self
            .conn
            .query_row(
                "SELECT payload_json FROM turns WHERE conversation_id = ?1 AND turn_index = ?2",
                params![conv_id, turn_index as i64],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| {
                ExporterError::NotFound(format!("Turn {turn_index} in {conv_id}"))
            })?;
        let turn: NormalizedTurn = serde_json::from_str(&json)?;
        Ok(turn.to_markdown(include_thoughts))
    }

    /// Loads the complete conversation (only used inside Rust core for exporting to files).
    pub fn load_full_conversation(&self, conv_id: &str) -> Result<NormalizedConversation> {
        let meta = self.get_conversation_meta(conv_id)?;
        let (sha256, source_filename): (String, Option<String>) = self.conn.query_row(
            "SELECT sha256, source_filename FROM conversations WHERE id = ?1",
            params![conv_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;

        let mut stmt = self.conn.prepare(
            "SELECT payload_json FROM turns WHERE conversation_id = ?1 ORDER BY turn_index ASC",
        )?;
        let rows = stmt.query_map(params![conv_id], |r| r.get::<_, String>(0))?;
        let mut turns = Vec::with_capacity(meta.turn_count as usize);
        for r in rows {
            turns.push(serde_json::from_str(&r?)?);
        }

        Ok(NormalizedConversation {
            sha256,
            title: meta.title,
            source_filename,
            created_at: meta.created_at,
            updated_at: meta.updated_at,
            model_id: meta.model_id,
            model_display_name: meta.model_display_name,
            total_tokens: meta.total_tokens,
            system_instruction: meta.system_instruction,
            run_settings: meta.run_settings,
            turns,
        })
    }

    pub fn load_raw_json(&self, conv_id: &str) -> Result<Vec<u8>> {
        let compressed: Vec<u8> = self
            .conn
            .query_row(
                "SELECT raw_json_zstd FROM conversations WHERE id = ?1",
                params![conv_id],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| ExporterError::NotFound(format!("Conversation {conv_id}")))?;
        Ok(zstd::stream::decode_all(compressed.as_slice())?)
    }

    pub fn create_project(&self, name: &str) -> Result<ProjectSummary> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(ExporterError::InvalidFormat(
                "Project name cannot be empty".into(),
            ));
        }
        let id = Uuid::new_v4().to_string();
        let created_at = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO projects (id, name, created_at) VALUES (?1, ?2, ?3)",
            params![id, trimmed, created_at],
        )?;
        Ok(ProjectSummary {
            id,
            name: trimmed.to_string(),
            created_at,
            conversations: Vec::new(),
        })
    }

    pub fn rename_project(&self, project_id: &str, new_name: &str) -> Result<()> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return Err(ExporterError::InvalidFormat(
                "Project name cannot be empty".into(),
            ));
        }
        let updated = self.conn.execute(
            "UPDATE projects SET name = ?1 WHERE id = ?2",
            params![trimmed, project_id],
        )?;
        if updated == 0 {
            return Err(ExporterError::NotFound(format!("Project {project_id}")));
        }
        Ok(())
    }

    /// Deleting a project returns its conversations to the main list (`ON DELETE SET NULL`).
    /// Conversations are NEVER deleted.
    pub fn delete_project(&self, project_id: &str) -> Result<()> {
        let deleted = self
            .conn
            .execute("DELETE FROM projects WHERE id = ?1", params![project_id])?;
        if deleted == 0 {
            return Err(ExporterError::NotFound(format!("Project {project_id}")));
        }
        Ok(())
    }

    pub fn move_conversation_to_project(
        &self,
        conv_id: &str,
        project_id: Option<&str>,
    ) -> Result<()> {
        let updated = self.conn.execute(
            "UPDATE conversations SET project_id = ?1 WHERE id = ?2",
            params![project_id, conv_id],
        )?;
        if updated == 0 {
            return Err(ExporterError::NotFound(format!("Conversation {conv_id}")));
        }
        Ok(())
    }

    pub fn rename_conversation(&mut self, conv_id: &str, new_title: &str) -> Result<()> {
        let trimmed = new_title.trim();
        if trimmed.is_empty() {
            return Err(ExporterError::InvalidFormat(
                "Conversation title cannot be empty".into(),
            ));
        }
        let tx = self.conn.transaction()?;
        let updated = tx.execute(
            "UPDATE conversations SET title = ?1 WHERE id = ?2",
            params![trimmed, conv_id],
        )?;
        if updated == 0 {
            return Err(ExporterError::NotFound(format!("Conversation {conv_id}")));
        }
        tx.execute(
            "UPDATE turns_fts SET title = ?1 WHERE conversation_id = ?2",
            params![trimmed, conv_id],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn delete_conversation(&mut self, conv_id: &str) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM turns_fts WHERE conversation_id = ?1",
            params![conv_id],
        )?;
        let deleted = tx.execute(
            "DELETE FROM conversations WHERE id = ?1",
            params![conv_id],
        )?;
        if deleted == 0 {
            return Err(ExporterError::NotFound(format!("Conversation {conv_id}")));
        }
        tx.commit()?;
        Ok(())
    }

    pub fn list_conversation_ids_for_project(&self, project_id: Option<&str>) -> Result<Vec<String>> {
        let mut out = Vec::new();
        match project_id {
            Some(pid) => {
                let mut stmt = self
                    .conn
                    .prepare("SELECT id FROM conversations WHERE project_id = ?1 ORDER BY COALESCE(updated_at, imported_at) DESC")?;
                let rows = stmt.query_map(params![pid], |r| r.get::<_, String>(0))?;
                for r in rows {
                    out.push(r?);
                }
            }
            None => {
                let mut stmt = self
                    .conn
                    .prepare("SELECT id FROM conversations ORDER BY COALESCE(updated_at, imported_at) DESC")?;
                let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
                for r in rows {
                    out.push(r?);
                }
            }
        }
        Ok(out)
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT value FROM app_settings WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()?)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO app_settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_all_settings(&self) -> Result<HashMap<String, String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT key, value FROM app_settings")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        let mut map = HashMap::new();
        for r in rows {
            let (k, v) = r?;
            map.insert(k, v);
        }
        Ok(map)
    }
}
