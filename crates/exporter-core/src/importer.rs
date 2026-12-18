use crate::db::{ImportItemOutcome, LibraryDb};
use crate::error::Result;
use crate::schema::{looks_like_json_object, parse_ai_studio_backup};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use walkdir::WalkDir;
use zip::ZipArchive;

/// Guardrails against zip bombs and abnormally large non-conversation files.
const MAX_SINGLE_BACKUP_BYTES: u64 = 128 * 1024 * 1024; // 128 MiB
const MAX_ZIP_ENTRIES: usize = 10_000;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ImportSummary {
    pub imported: usize,
    pub duplicates_skipped: usize,
    pub ignored_non_backups: usize,
    pub errors: Vec<String>,
    pub imported_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportProgress {
    pub current_file: String,
    pub processed: usize,
    #[serde(default)]
    pub total: Option<usize>,
    pub imported: usize,
    pub skipped: usize,
}

/// Fast pre-scan over input paths (and ZIP central directories) to estimate total import items.
fn count_import_candidates(paths: &[impl AsRef<Path>]) -> usize {
    let mut total = 0usize;
    for raw_path in paths {
        let path = raw_path.as_ref();
        if !path.exists() {
            continue;
        }
        if path.is_dir() {
            for entry in WalkDir::new(path).follow_links(false).into_iter().flatten() {
                if !entry.file_type().is_file() {
                    continue;
                }
                let p = entry.path();
                let rel = p.strip_prefix(path).unwrap_or(p);
                if is_hidden_or_system_file(rel) {
                    continue;
                }
                total += count_file_or_zip_entries(p);
            }
        } else {
            total += count_file_or_zip_entries(path);
        }
    }
    total
}

fn count_file_or_zip_entries(path: &Path) -> usize {
    if path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("zip"))
        .unwrap_or(false)
    {
        if let Ok(file) = File::open(path) {
            if let Ok(mut archive) = ZipArchive::new(file) {
                let limit = archive.len().min(MAX_ZIP_ENTRIES);
                let mut count = 0usize;
                for idx in 0..limit {
                    if let Ok(entry) = archive.by_index(idx) {
                        if entry.is_dir()
                            || entry.size() == 0
                            || entry.size() > MAX_SINGLE_BACKUP_BYTES
                        {
                            continue;
                        }
                        if is_hidden_or_system_file(Path::new(entry.name())) {
                            continue;
                        }
                        count += 1;
                    }
                }
                return count;
            }
        }
    }
    1
}

/// Imports arbitrary local files (extensionless JSON, `.json`), directories (recursively),
/// and Google Drive / Takeout `.zip` archives into the SQLite library with SHA-256 deduplication.
pub fn import_paths_into_db<F>(
    db: &mut LibraryDb,
    paths: &[impl AsRef<Path>],
    project_id: Option<&str>,
    mut on_progress: F,
) -> Result<ImportSummary>
where
    F: FnMut(ImportProgress),
{
    let mut summary = ImportSummary::default();
    let mut processed = 0usize;
    let mut total = count_import_candidates(paths);

    for raw_path in paths {
        let path = raw_path.as_ref();
        if !path.exists() {
            summary
                .errors
                .push(format!("Path does not exist: {}", path.display()));
            continue;
        }
        if path.is_dir() {
            for entry in WalkDir::new(path).follow_links(false).into_iter().flatten() {
                if !entry.file_type().is_file() {
                    continue;
                }
                let p = entry.path();
                let rel = p.strip_prefix(path).unwrap_or(p);
                if is_hidden_or_system_file(rel) {
                    continue;
                }
                process_single_file(
                    db,
                    p,
                    project_id,
                    &mut summary,
                    &mut processed,
                    &mut total,
                    &mut on_progress,
                );
            }
        } else {
            process_single_file(
                db,
                path,
                project_id,
                &mut summary,
                &mut processed,
                &mut total,
                &mut on_progress,
            );
        }
    }

    Ok(summary)
}

/// Extracts a clean display filename from either a local path or an Android SAF `content://` URI
/// (decoding UTF-8 percent escapes such as `primary%3ADownload%2FMy%20Chat`).
pub fn filename_from_uri_or_path(raw: &str) -> String {
    let without_query = raw.split(['?', '#']).next().unwrap_or(raw);
    let decoded = percent_decode_utf8(without_query);
    let last_slash = decoded
        .rsplit(['/', '\\'])
        .find(|seg| !seg.is_empty())
        .unwrap_or("Untitled");
    let after_colon = last_slash
        .rsplit(':')
        .find(|seg| !seg.is_empty())
        .unwrap_or(last_slash);
    let trimmed = after_colon.trim();
    if trimmed.is_empty() {
        "Untitled".to_string()
    } else {
        trimmed.to_string()
    }
}

fn percent_decode_utf8(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Imports raw bytes (single backup JSON or `.zip` archive) directly into the library,
/// updating an existing `ImportSummary` and reporting progress. Used on Android for
/// Storage Access Framework `content://` URIs read through `tauri-plugin-fs`.
pub fn import_bytes_into_summary<F>(
    db: &mut LibraryDb,
    filename: &str,
    bytes: &[u8],
    project_id: Option<&str>,
    summary: &mut ImportSummary,
    processed: &mut usize,
    total: Option<usize>,
    on_progress: &mut F,
) where
    F: FnMut(ImportProgress),
{
    if bytes.is_empty() || bytes.len() as u64 > MAX_SINGLE_BACKUP_BYTES {
        summary.ignored_non_backups += 1;
        return;
    }

    if bytes.starts_with(b"PK\x03\x04") {
        let cursor = std::io::Cursor::new(bytes);
        let mut archive = match ZipArchive::new(cursor) {
            Ok(a) => a,
            Err(e) => {
                summary.errors.push(format!("{filename}: {e}"));
                return;
            }
        };
        let limit = archive.len().min(MAX_ZIP_ENTRIES);
        let mut zip_valid = 0usize;
        for idx in 0..limit {
            if let Ok(entry) = archive.by_index(idx) {
                if !entry.is_dir()
                    && entry.size() > 0
                    && entry.size() <= MAX_SINGLE_BACKUP_BYTES
                    && !is_hidden_or_system_file(Path::new(entry.name()))
                {
                    zip_valid += 1;
                }
            }
        }
        let effective_total = Some(
            total
                .map(|t| t.saturating_sub(1).saturating_add(zip_valid))
                .unwrap_or(zip_valid)
                .max(*processed + zip_valid),
        );

        for idx in 0..limit {
            let entry = match archive.by_index(idx) {
                Ok(e) => e,
                Err(_) => continue,
            };
            if entry.is_dir() || entry.size() == 0 || entry.size() > MAX_SINGLE_BACKUP_BYTES {
                continue;
            }
            let entry_path = Path::new(entry.name());
            if is_hidden_or_system_file(entry_path) {
                continue;
            }
            let entry_name = entry_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(filename)
                .to_string();

            *processed += 1;
            on_progress(ImportProgress {
                current_file: entry_name.clone(),
                processed: *processed,
                total: effective_total.map(|t| t.max(*processed)),
                imported: summary.imported,
                skipped: summary.duplicates_skipped + summary.ignored_non_backups,
            });

            let mut buf = Vec::with_capacity(entry.size().min(4 * 1024 * 1024) as usize);
            if entry
                .take(MAX_SINGLE_BACKUP_BYTES)
                .read_to_end(&mut buf)
                .is_err()
            {
                summary.ignored_non_backups += 1;
                continue;
            }
            if !looks_like_json_object(&buf) {
                summary.ignored_non_backups += 1;
                continue;
            }
            match parse_ai_studio_backup(&buf, Some(&entry_name)) {
                Ok(conv) => match db.insert_conversation(&conv, &buf, project_id) {
                    Ok(ImportItemOutcome::Imported(id)) => {
                        summary.imported += 1;
                        summary.imported_ids.push(id);
                    }
                    Ok(ImportItemOutcome::Duplicate) => summary.duplicates_skipped += 1,
                    Ok(ImportItemOutcome::Ignored) => summary.ignored_non_backups += 1,
                    Err(e) => summary.errors.push(format!("{entry_name}: {e}")),
                },
                Err(_) => summary.ignored_non_backups += 1,
            }
        }
        return;
    }

    *processed += 1;
    on_progress(ImportProgress {
        current_file: filename.to_string(),
        processed: *processed,
        total: total.map(|t| t.max(*processed)),
        imported: summary.imported,
        skipped: summary.duplicates_skipped + summary.ignored_non_backups,
    });

    if !looks_like_json_object(bytes) {
        summary.ignored_non_backups += 1;
        return;
    }

    match parse_ai_studio_backup(bytes, Some(filename)) {
        Ok(conv) => match db.insert_conversation(&conv, bytes, project_id) {
            Ok(ImportItemOutcome::Imported(id)) => {
                summary.imported += 1;
                summary.imported_ids.push(id);
            }
            Ok(ImportItemOutcome::Duplicate) => summary.duplicates_skipped += 1,
            Ok(ImportItemOutcome::Ignored) => summary.ignored_non_backups += 1,
            Err(e) => summary.errors.push(format!("{filename}: {e}")),
        },
        Err(_) => summary.ignored_non_backups += 1,
    }
}

/// Imports raw bytes directly (used on Android when reading content:// URIs via SAF).
pub fn import_bytes_into_db(
    db: &mut LibraryDb,
    filename: &str,
    bytes: &[u8],
    project_id: Option<&str>,
) -> Result<ImportItemOutcome> {
    let mut summary = ImportSummary::default();
    let mut processed = 0usize;
    import_bytes_into_summary(
        db,
        filename,
        bytes,
        project_id,
        &mut summary,
        &mut processed,
        Some(1),
        &mut |_| {},
    );
    if let Some(id) = summary.imported_ids.into_iter().last() {
        Ok(ImportItemOutcome::Imported(id))
    } else if summary.duplicates_skipped > 0 {
        Ok(ImportItemOutcome::Duplicate)
    } else {
        Ok(ImportItemOutcome::Ignored)
    }
}

fn process_single_file<F>(
    db: &mut LibraryDb,
    path: &Path,
    project_id: Option<&str>,
    summary: &mut ImportSummary,
    processed: &mut usize,
    total: &mut usize,
    on_progress: &mut F,
) where
    F: FnMut(ImportProgress),
{
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled")
        .to_string();

    if path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("zip"))
        .unwrap_or(false)
    {
        process_zip_file(db, path, project_id, summary, processed, total, on_progress);
        return;
    }

    *processed += 1;
    if *total < *processed {
        *total = *processed;
    }
    on_progress(ImportProgress {
        current_file: filename.clone(),
        processed: *processed,
        total: Some(*total),
        imported: summary.imported,
        skipped: summary.duplicates_skipped + summary.ignored_non_backups,
    });

    let meta = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(e) => {
            summary.errors.push(format!("{filename}: {e}"));
            return;
        }
    };
    if meta.len() == 0 || meta.len() > MAX_SINGLE_BACKUP_BYTES {
        summary.ignored_non_backups += 1;
        return;
    }

    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) => {
            summary.errors.push(format!("{filename}: {e}"));
            return;
        }
    };

    // Peek first 64 bytes to skip non-JSON files without reading them fully.
    let mut head = [0u8; 64];
    let n = match file.read(&mut head) {
        Ok(n) => n,
        Err(e) => {
            summary.errors.push(format!("{filename}: {e}"));
            return;
        }
    };
    if !looks_like_json_object(&head[..n]) {
        summary.ignored_non_backups += 1;
        return;
    }

    let mut bytes = Vec::with_capacity(meta.len() as usize);
    bytes.extend_from_slice(&head[..n]);
    if let Err(e) = file.read_to_end(&mut bytes) {
        summary.errors.push(format!("{filename}: {e}"));
        return;
    }

    match parse_ai_studio_backup(&bytes, Some(&filename)) {
        Ok(conv) => match db.insert_conversation(&conv, &bytes, project_id) {
            Ok(ImportItemOutcome::Imported(id)) => {
                summary.imported += 1;
                summary.imported_ids.push(id);
            }
            Ok(ImportItemOutcome::Duplicate) => {
                summary.duplicates_skipped += 1;
            }
            Ok(ImportItemOutcome::Ignored) => {
                summary.ignored_non_backups += 1;
            }
            Err(e) => summary.errors.push(format!("{filename}: {e}")),
        },
        Err(_) => {
            summary.ignored_non_backups += 1;
        }
    }
}

fn process_zip_file<F>(
    db: &mut LibraryDb,
    path: &Path,
    project_id: Option<&str>,
    summary: &mut ImportSummary,
    processed: &mut usize,
    total: &mut usize,
    on_progress: &mut F,
) where
    F: FnMut(ImportProgress),
{
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) => {
            summary.errors.push(format!("{}: {e}", path.display()));
            return;
        }
    };
    let mut archive = match ZipArchive::new(file) {
        Ok(a) => a,
        Err(e) => {
            summary.errors.push(format!("{}: {e}", path.display()));
            return;
        }
    };

    let limit = archive.len().min(MAX_ZIP_ENTRIES);
    for idx in 0..limit {
        let entry = match archive.by_index(idx) {
            Ok(e) => e,
            Err(_) => continue,
        };
        if entry.is_dir() || entry.size() == 0 || entry.size() > MAX_SINGLE_BACKUP_BYTES {
            continue;
        }
        let entry_path = Path::new(entry.name());
        if is_hidden_or_system_file(entry_path) {
            continue;
        }
        let entry_name = entry_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_string();

        *processed += 1;
        if *total < *processed {
            *total = *processed;
        }
        on_progress(ImportProgress {
            current_file: entry_name.clone(),
            processed: *processed,
            total: Some(*total),
            imported: summary.imported,
            skipped: summary.duplicates_skipped + summary.ignored_non_backups,
        });

        let mut buf = Vec::with_capacity(entry.size().min(4 * 1024 * 1024) as usize);
        if entry
            .take(MAX_SINGLE_BACKUP_BYTES)
            .read_to_end(&mut buf)
            .is_err()
        {
            summary.ignored_non_backups += 1;
            continue;
        }
        if !looks_like_json_object(&buf) {
            summary.ignored_non_backups += 1;
            continue;
        }
        match parse_ai_studio_backup(&buf, Some(&entry_name)) {
            Ok(conv) => match db.insert_conversation(&conv, &buf, project_id) {
                Ok(ImportItemOutcome::Imported(id)) => {
                    summary.imported += 1;
                    summary.imported_ids.push(id);
                }
                Ok(ImportItemOutcome::Duplicate) => summary.duplicates_skipped += 1,
                Ok(ImportItemOutcome::Ignored) => summary.ignored_non_backups += 1,
                Err(e) => summary.errors.push(format!("{entry_name}: {e}")),
            },
            Err(_) => summary.ignored_non_backups += 1,
        }
    }
}

fn is_hidden_or_system_file(path: &Path) -> bool {
    path.components().any(|c| {
        let s = c.as_os_str().to_string_lossy();
        s.starts_with('.') || s == "__MACOSX"
    })
}
