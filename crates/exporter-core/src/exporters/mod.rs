pub mod docx;
pub mod html;
pub mod markdown;
pub mod pdf;
pub mod tabular;

use crate::db::LibraryDb;
use crate::error::Result;
use crate::schema::NormalizedConversation;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Html,
    Pdf,
    Markdown,
    Txt,
    Json,
    Docx,
    Jsonl,
    Csv,
}

impl ExportFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            ExportFormat::Html => "html",
            ExportFormat::Pdf => "pdf",
            ExportFormat::Markdown => "md",
            ExportFormat::Txt => "txt",
            ExportFormat::Json => "json",
            ExportFormat::Docx => "docx",
            ExportFormat::Jsonl => "jsonl",
            ExportFormat::Csv => "csv",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportTheme {
    AntigravityDark,
    AiStudioDark,
    AiStudioLight,
    PrintClean,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JsonExportVariant {
    NormalizedPretty,
    OriginalRaw,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportOptions {
    pub format: ExportFormat,
    pub theme: ExportTheme,
    pub include_thoughts: bool,
    pub include_run_settings: bool,
    pub include_timestamps_and_tokens: bool,
    pub json_variant: JsonExportVariant,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            format: ExportFormat::Html,
            theme: ExportTheme::AiStudioDark,
            include_thoughts: true,
            include_run_settings: true,
            include_timestamps_and_tokens: true,
            json_variant: JsonExportVariant::NormalizedPretty,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportProgress {
    pub current_title: String,
    pub completed: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchExportResult {
    pub exported_count: usize,
    pub output_paths: Vec<String>,
    pub errors: Vec<String>,
}

pub fn export_conversation_to_bytes(
    conv: &NormalizedConversation,
    raw_json: Option<&[u8]>,
    opts: &ExportOptions,
) -> Result<Vec<u8>> {
    match opts.format {
        ExportFormat::Html => Ok(html::render_html(conv, opts).into_bytes()),
        ExportFormat::Pdf => pdf::render_pdf(conv, opts),
        ExportFormat::Markdown => Ok(markdown::render_markdown(conv, opts).into_bytes()),
        ExportFormat::Txt => Ok(tabular::render_txt(conv, opts).into_bytes()),
        ExportFormat::Json => tabular::render_json(conv, raw_json, opts),
        ExportFormat::Docx => docx::render_docx(conv, opts),
        ExportFormat::Jsonl => Ok(tabular::render_jsonl(conv, opts)?.into_bytes()),
        ExportFormat::Csv => tabular::render_csv(conv, opts),
    }
}

pub fn export_conversation_to_file(
    db: &LibraryDb,
    conv_id: &str,
    dest_path: impl AsRef<Path>,
    opts: &ExportOptions,
) -> Result<PathBuf> {
    let conv = db.load_full_conversation(conv_id)?;
    let raw_json = if opts.format == ExportFormat::Json
        && opts.json_variant == JsonExportVariant::OriginalRaw
    {
        Some(db.load_raw_json(conv_id)?)
    } else {
        None
    };
    let bytes = export_conversation_to_bytes(&conv, raw_json.as_deref(), opts)?;
    let path = dest_path.as_ref().to_path_buf();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, bytes)?;
    Ok(path)
}

pub fn batch_export_to_dir<F>(
    db: &LibraryDb,
    conv_ids: &[String],
    dest_dir: impl AsRef<Path>,
    opts: &ExportOptions,
    mut on_progress: F,
) -> Result<BatchExportResult>
where
    F: FnMut(ExportProgress),
{
    let dest = dest_dir.as_ref();
    std::fs::create_dir_all(dest)?;
    let total = conv_ids.len();
    let mut result = BatchExportResult {
        exported_count: 0,
        output_paths: Vec::new(),
        errors: Vec::new(),
    };
    let mut used_names = std::collections::HashSet::new();

    for (idx, conv_id) in conv_ids.iter().enumerate() {
        let conv = match db.load_full_conversation(conv_id) {
            Ok(c) => c,
            Err(e) => {
                result.errors.push(format!("{conv_id}: {e}"));
                continue;
            }
        };
        on_progress(ExportProgress {
            current_title: conv.title.clone(),
            completed: idx,
            total,
        });

        let raw_json = if opts.format == ExportFormat::Json
            && opts.json_variant == JsonExportVariant::OriginalRaw
        {
            db.load_raw_json(conv_id).ok()
        } else {
            None
        };

        match export_conversation_to_bytes(&conv, raw_json.as_deref(), opts) {
            Ok(bytes) => {
                let stem = sanitize_filename(&conv.title);
                let ext = opts.format.extension();
                let mut candidate = format!("{stem}.{ext}");
                let mut suffix = 2usize;
                while !used_names.insert(candidate.to_lowercase()) {
                    candidate = format!("{stem}-{suffix}.{ext}");
                    suffix += 1;
                }
                let out_path = dest.join(candidate);
                if let Err(e) = std::fs::write(&out_path, bytes) {
                    result.errors.push(format!("{}: {e}", conv.title));
                } else {
                    result.exported_count += 1;
                    result
                        .output_paths
                        .push(out_path.to_string_lossy().to_string());
                }
            }
            Err(e) => result.errors.push(format!("{}: {e}", conv.title)),
        }
    }

    on_progress(ExportProgress {
        current_title: String::new(),
        completed: total,
        total,
    });
    Ok(result)
}

pub fn batch_export_to_zip<F>(
    db: &LibraryDb,
    conv_ids: &[String],
    zip_path: impl AsRef<Path>,
    opts: &ExportOptions,
    mut on_progress: F,
) -> Result<BatchExportResult>
where
    F: FnMut(ExportProgress),
{
    if let Some(parent) = zip_path.as_ref().parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file = File::create(zip_path.as_ref())?;
    let mut writer = zip::ZipWriter::new(file);
    let zip_opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let total = conv_ids.len();
    let mut result = BatchExportResult {
        exported_count: 0,
        output_paths: Vec::new(),
        errors: Vec::new(),
    };
    let mut used_names = std::collections::HashSet::new();

    for (idx, conv_id) in conv_ids.iter().enumerate() {
        let conv = match db.load_full_conversation(conv_id) {
            Ok(c) => c,
            Err(e) => {
                result.errors.push(format!("{conv_id}: {e}"));
                continue;
            }
        };
        on_progress(ExportProgress {
            current_title: conv.title.clone(),
            completed: idx,
            total,
        });
        let raw_json = if opts.format == ExportFormat::Json
            && opts.json_variant == JsonExportVariant::OriginalRaw
        {
            db.load_raw_json(conv_id).ok()
        } else {
            None
        };
        match export_conversation_to_bytes(&conv, raw_json.as_deref(), opts) {
            Ok(bytes) => {
                let stem = sanitize_filename(&conv.title);
                let ext = opts.format.extension();
                let mut candidate = format!("{stem}.{ext}");
                let mut suffix = 2usize;
                while !used_names.insert(candidate.to_lowercase()) {
                    candidate = format!("{stem}-{suffix}.{ext}");
                    suffix += 1;
                }
                writer.start_file(&candidate, zip_opts)?;
                writer.write_all(&bytes)?;
                result.exported_count += 1;
            }
            Err(e) => result.errors.push(format!("{}: {e}", conv.title)),
        }
    }

    writer.finish()?;
    result
        .output_paths
        .push(zip_path.as_ref().to_string_lossy().to_string());
    on_progress(ExportProgress {
        current_title: String::new(),
        completed: total,
        total,
    });
    Ok(result)
}

pub fn sanitize_filename(title: &str) -> String {
    let mut out: String = title
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\n' | '\r' | '\t' => '_',
            other => other,
        })
        .collect();
    out = out.trim().trim_matches('.').to_string();
    if out.is_empty() {
        out = "conversation".into();
    }
    if out.chars().count() > 96 {
        out = out.chars().take(96).collect();
    }
    out
}
