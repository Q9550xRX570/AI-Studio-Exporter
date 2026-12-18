use exporter_core::db::{
    ConversationMeta, ImportItemOutcome, LibraryDb, ProjectSummary, SidebarSnapshot, SortOrder,
};
use exporter_core::exporters::{
    BatchExportResult, ExportOptions, ExportProgress, batch_export_to_dir, batch_export_to_zip,
    export_conversation_to_bytes, export_conversation_to_file,
};
use exporter_core::importer::{
    ImportProgress, ImportSummary, filename_from_uri_or_path, import_bytes_into_db,
    import_bytes_into_summary, import_paths_into_db,
};
use exporter_core::mapping::{MappedTurnVm, UiMode};
use exporter_core::search::{
    ConversationFindResult, GlobalSearchHit, find_in_conversation, search_all_conversations,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Mutex;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};

pub struct AppState {
    db: Mutex<LibraryDb>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BatchExportRequest {
    pub conversation_ids: Option<Vec<String>>,
    pub project_id: Option<String>,
    pub destination: String,
    pub as_zip: bool,
    pub options: ExportOptions,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SingleExportRequest {
    pub conversation_id: String,
    pub destination: String,
    pub options: ExportOptions,
}

fn map_err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn write_bytes_to_content_uri(app: &AppHandle, uri: &str, bytes: &[u8]) -> Result<(), String> {
    let Ok(file_path) = FilePath::from_str(uri);
    let mut trunc_opts = OpenOptions::new();
    trunc_opts.write(true).truncate(true).create(true);
    let mut file = app
        .fs()
        .open(file_path.clone(), trunc_opts)
        .or_else(|_| {
            let mut write_opts = OpenOptions::new();
            write_opts.write(true).create(true);
            app.fs().open(file_path, write_opts)
        })
        .map_err(map_err)?;
    file.write_all(bytes).map_err(map_err)?;
    file.flush().map_err(map_err)?;
    Ok(())
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Result<HashMap<String, String>, String> {
    let db = state.db.lock().map_err(map_err)?;
    db.get_all_settings().map_err(map_err)
}

#[tauri::command]
fn set_setting(state: State<'_, AppState>, key: String, value: String) -> Result<(), String> {
    let db = state.db.lock().map_err(map_err)?;
    db.set_setting(&key, &value).map_err(map_err)
}

#[tauri::command]
fn list_sidebar_state(
    state: State<'_, AppState>,
    sort: SortOrder,
) -> Result<SidebarSnapshot, String> {
    let db = state.db.lock().map_err(map_err)?;
    db.list_sidebar(sort).map_err(map_err)
}

#[tauri::command]
fn import_paths(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    project_id: Option<String>,
    on_progress: Channel<ImportProgress>,
) -> Result<ImportSummary, String> {
    let mut db = state.db.lock().map_err(map_err)?;
    let mut local_paths: Vec<PathBuf> = Vec::new();
    let mut uri_paths: Vec<String> = Vec::new();

    for raw in paths {
        if raw.starts_with("content://") {
            uri_paths.push(raw);
        } else if raw.starts_with("file://") {
            let Ok(fp) = FilePath::from_str(&raw);
            if let Ok(local) = fp.into_path() {
                if local.exists() {
                    local_paths.push(local);
                    continue;
                }
            }
            uri_paths.push(raw);
        } else if Path::new(&raw).exists() {
            local_paths.push(PathBuf::from(raw));
        } else {
            uri_paths.push(raw);
        }
    }

    let mut summary = if local_paths.is_empty() {
        ImportSummary::default()
    } else {
        import_paths_into_db(&mut db, &local_paths, project_id.as_deref(), |progress| {
            let _ = on_progress.send(progress);
        })
        .map_err(map_err)?
    };

    let mut processed =
        summary.imported + summary.duplicates_skipped + summary.ignored_non_backups;
    let uri_total = processed + uri_paths.len();
    for raw_uri in uri_paths {
        let filename = filename_from_uri_or_path(&raw_uri);
        let Ok(file_path) = FilePath::from_str(&raw_uri);
        match app.fs().read(file_path) {
            Ok(bytes) => {
                import_bytes_into_summary(
                    &mut db,
                    &filename,
                    &bytes,
                    project_id.as_deref(),
                    &mut summary,
                    &mut processed,
                    Some(uri_total),
                    &mut |progress| {
                        let _ = on_progress.send(progress);
                    },
                );
            }
            Err(e) => {
                summary.errors.push(format!("{filename}: {e}"));
            }
        }
    }

    Ok(summary)
}

#[tauri::command]
fn import_raw_file(
    state: State<'_, AppState>,
    filename: String,
    bytes: Vec<u8>,
    project_id: Option<String>,
) -> Result<Option<String>, String> {
    let mut db = state.db.lock().map_err(map_err)?;
    match import_bytes_into_db(&mut db, &filename, &bytes, project_id.as_deref()).map_err(map_err)?
    {
        ImportItemOutcome::Imported(id) => Ok(Some(id)),
        ImportItemOutcome::Duplicate | ImportItemOutcome::Ignored => Ok(None),
    }
}

#[tauri::command]
fn open_conversation_meta(
    state: State<'_, AppState>,
    conv_id: String,
) -> Result<ConversationMeta, String> {
    let db = state.db.lock().map_err(map_err)?;
    db.get_conversation_meta(&conv_id).map_err(map_err)
}

/// Paginated turn window fetch so WebView never receives huge conversation JSON blobs.
#[tauri::command]
fn get_turn_window(
    state: State<'_, AppState>,
    conv_id: String,
    mode: UiMode,
    start_turn: u32,
    limit: u32,
) -> Result<Vec<MappedTurnVm>, String> {
    let db = state.db.lock().map_err(map_err)?;
    db.get_turn_window(&conv_id, mode, start_turn, limit)
        .map_err(map_err)
}

#[tauri::command]
fn get_turn_markdown(
    state: State<'_, AppState>,
    conv_id: String,
    turn_index: u32,
    include_thoughts: bool,
) -> Result<String, String> {
    let db = state.db.lock().map_err(map_err)?;
    db.get_turn_markdown(&conv_id, turn_index, include_thoughts)
        .map_err(map_err)
}

#[tauri::command]
fn search_all(
    state: State<'_, AppState>,
    query: String,
    limit: u32,
) -> Result<Vec<GlobalSearchHit>, String> {
    let db = state.db.lock().map_err(map_err)?;
    search_all_conversations(&db, &query, limit).map_err(map_err)
}

#[tauri::command]
fn find_in_conv(
    state: State<'_, AppState>,
    conv_id: String,
    query: String,
) -> Result<ConversationFindResult, String> {
    let db = state.db.lock().map_err(map_err)?;
    find_in_conversation(&db, &conv_id, &query).map_err(map_err)
}

#[tauri::command]
fn create_project(state: State<'_, AppState>, name: String) -> Result<ProjectSummary, String> {
    let db = state.db.lock().map_err(map_err)?;
    db.create_project(&name).map_err(map_err)
}

#[tauri::command]
fn rename_project(
    state: State<'_, AppState>,
    project_id: String,
    new_name: String,
) -> Result<(), String> {
    let db = state.db.lock().map_err(map_err)?;
    db.rename_project(&project_id, &new_name).map_err(map_err)
}

#[tauri::command]
fn delete_project(state: State<'_, AppState>, project_id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(map_err)?;
    db.delete_project(&project_id).map_err(map_err)
}

#[tauri::command]
fn move_conversation(
    state: State<'_, AppState>,
    conv_id: String,
    project_id: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(map_err)?;
    db.move_conversation_to_project(&conv_id, project_id.as_deref())
        .map_err(map_err)
}

#[tauri::command]
fn rename_conversation(
    state: State<'_, AppState>,
    conv_id: String,
    new_title: String,
) -> Result<(), String> {
    let mut db = state.db.lock().map_err(map_err)?;
    db.rename_conversation(&conv_id, &new_title)
        .map_err(map_err)
}

#[tauri::command]
fn delete_conversation(state: State<'_, AppState>, conv_id: String) -> Result<(), String> {
    let mut db = state.db.lock().map_err(map_err)?;
    db.delete_conversation(&conv_id).map_err(map_err)
}

#[tauri::command]
fn export_single(
    app: AppHandle,
    state: State<'_, AppState>,
    req: SingleExportRequest,
) -> Result<String, String> {
    let db = state.db.lock().map_err(map_err)?;
    if req.destination.starts_with("content://") {
        let conv = db
            .load_full_conversation(&req.conversation_id)
            .map_err(map_err)?;
        let raw = db.load_raw_json(&req.conversation_id).ok();
        let bytes = export_conversation_to_bytes(&conv, raw.as_deref(), &req.options)
            .map_err(map_err)?;
        write_bytes_to_content_uri(&app, &req.destination, &bytes)?;
        return Ok(req.destination);
    }
    let path = export_conversation_to_file(&db, &req.conversation_id, &req.destination, &req.options)
        .map_err(map_err)?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
fn export_batch(
    app: AppHandle,
    state: State<'_, AppState>,
    req: BatchExportRequest,
    on_progress: Channel<ExportProgress>,
) -> Result<BatchExportResult, String> {
    let db = state.db.lock().map_err(map_err)?;
    let ids = match req.conversation_ids {
        Some(list) if !list.is_empty() => list,
        _ => db
            .list_conversation_ids_for_project(req.project_id.as_deref())
            .map_err(map_err)?,
    };

    if req.as_zip && req.destination.starts_with("content://") {
        let cache_dir = app
            .path()
            .app_cache_dir()
            .unwrap_or_else(|_| std::env::temp_dir());
        std::fs::create_dir_all(&cache_dir).map_err(map_err)?;
        let ts = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
        let tmp_zip = cache_dir.join(format!("export-{ts}.zip"));
        let res = batch_export_to_zip(&db, &ids, &tmp_zip, &req.options, |progress| {
            let _ = on_progress.send(progress);
        })
        .map_err(map_err)?;
        let zip_bytes = std::fs::read(&tmp_zip).map_err(map_err)?;
        let _ = std::fs::remove_file(&tmp_zip);
        write_bytes_to_content_uri(&app, &req.destination, &zip_bytes)?;
        return Ok(BatchExportResult {
            exported_count: res.exported_count,
            output_paths: vec![req.destination],
            errors: res.errors,
        });
    }

    if req.as_zip {
        batch_export_to_zip(&db, &ids, &req.destination, &req.options, |progress| {
            let _ = on_progress.send(progress);
        })
        .map_err(map_err)
    } else {
        batch_export_to_dir(&db, &ids, &req.destination, &req.options, |progress| {
            let _ = on_progress.send(progress);
        })
        .map_err(map_err)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_local_data_dir()
                .unwrap_or_else(|_| PathBuf::from("."));
            let db_path = data_dir.join("library.sqlite3");
            let db = LibraryDb::open(&db_path)?;
            app.manage(AppState { db: Mutex::new(db) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_setting,
            list_sidebar_state,
            import_paths,
            import_raw_file,
            open_conversation_meta,
            get_turn_window,
            get_turn_markdown,
            search_all,
            find_in_conv,
            create_project,
            rename_project,
            delete_project,
            move_conversation,
            rename_conversation,
            delete_conversation,
            export_single,
            export_batch,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AI Studio Exporter");
}
