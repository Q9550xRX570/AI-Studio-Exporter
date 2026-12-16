use crate::db::LibraryDb;
use crate::error::Result;
use rusqlite::params;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalSearchHit {
    pub conversation_id: String,
    pub title: String,
    pub turn_index: u32,
    pub snippet: String,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnMatchLocation {
    pub turn_index: u32,
    pub match_index_in_turn: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationFindResult {
    pub query: String,
    pub total_matches: usize,
    pub matches: Vec<TurnMatchLocation>,
}

/// Builds a safe FTS5 prefix query from arbitrary user text.
fn sanitize_fts5_query(raw: &str) -> Option<String> {
    let tokens: Vec<String> = raw
        .split_whitespace()
        .map(|tok| {
            tok.chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect::<String>()
        })
        .filter(|s| !s.is_empty())
        .map(|s| format!("\"{s}\"*"))
        .collect();
    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(" AND "))
    }
}

/// Cross-conversation full-text search powered by SQLite FTS5.
pub fn search_all_conversations(
    db: &LibraryDb,
    query: &str,
    limit: u32,
) -> Result<Vec<GlobalSearchHit>> {
    let Some(fts_query) = sanitize_fts5_query(query) else {
        return Ok(Vec::new());
    };
    let clamped = limit.clamp(1, 200) as i64;
    let mut stmt = db.conn().prepare(
        "SELECT
            turns_fts.conversation_id,
            c.title,
            turns_fts.turn_index,
            snippet(turns_fts, 3, '[[', ']]', '…', 18),
            c.updated_at
         FROM turns_fts
         JOIN conversations c ON c.id = turns_fts.conversation_id
         WHERE turns_fts MATCH ?1
         ORDER BY bm25(turns_fts, 0.0, 0.0, 2.0, 1.0)
         LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![fts_query, clamped], |r| {
        Ok(GlobalSearchHit {
            conversation_id: r.get(0)?,
            title: r.get(1)?,
            turn_index: r.get::<_, i64>(2)? as u32,
            snippet: r.get(3)?,
            updated_at: r.get(4)?,
        })
    })?;

    let mut hits = Vec::new();
    for r in rows {
        hits.push(r?);
    }
    Ok(hits)
}

/// Case-insensitive (Turkish-aware) find-in-conversation across ALL turns (including virtualized off-screen turns).
pub fn find_in_conversation(
    db: &LibraryDb,
    conv_id: &str,
    query: &str,
) -> Result<ConversationFindResult> {
    let needle = turkish_lower(query.trim());
    if needle.is_empty() {
        return Ok(ConversationFindResult {
            query: String::new(),
            total_matches: 0,
            matches: Vec::new(),
        });
    }

    let mut stmt = db.conn().prepare(
        "SELECT turn_index, plain_text FROM turns
         WHERE conversation_id = ?1 ORDER BY turn_index ASC",
    )?;
    let rows = stmt.query_map(params![conv_id], |r| {
        Ok((r.get::<_, i64>(0)? as u32, r.get::<_, String>(1)?))
    })?;

    let mut matches = Vec::new();
    for r in rows {
        let (turn_index, plain) = r?;
        let hay = turkish_lower(&plain);
        let mut local_idx = 0u32;
        let mut start = 0usize;
        while let Some(pos) = hay[start..].find(&needle) {
            matches.push(TurnMatchLocation {
                turn_index,
                match_index_in_turn: local_idx,
            });
            local_idx += 1;
            start += pos + needle.len();
        }
    }

    Ok(ConversationFindResult {
        query: query.to_string(),
        total_matches: matches.len(),
        matches,
    })
}

fn turkish_lower(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            'İ' => out.push('i'),
            'I' => out.push('ı'),
            other => {
                for lc in other.to_lowercase() {
                    out.push(lc);
                }
            }
        }
    }
    out
}
