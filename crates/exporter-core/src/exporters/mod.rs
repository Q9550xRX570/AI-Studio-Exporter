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

use crate::models::display_name_for_model;
use crate::schema::{NormalizedRunSettings, NormalizedTurn, TurnRole};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ExportLanguage {
    #[default]
    En,
    Tr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ExportRoleFilter {
    #[default]
    All,
    User,
    Model,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportOptions {
    pub format: ExportFormat,
    pub theme: ExportTheme,
    pub include_thoughts: bool,
    pub include_run_settings: bool,
    pub include_timestamps_and_tokens: bool,
    pub json_variant: JsonExportVariant,
    #[serde(default)]
    pub language: ExportLanguage,
    #[serde(default)]
    pub role_filter: ExportRoleFilter,
    #[serde(default)]
    pub turn_start: Option<u32>,
    #[serde(default)]
    pub turn_end: Option<u32>,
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
            language: ExportLanguage::En,
            role_filter: ExportRoleFilter::All,
            turn_start: None,
            turn_end: None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ExportStrings {
    pub lang_code: &'static str,
    pub user: &'static str,
    pub model: &'static str,
    pub thoughts: &'static str,
    pub thought_singular: &'static str,
    pub response: &'static str,
    pub system_instructions: &'static str,
    pub run_settings: &'static str,
    pub model_label: &'static str,
    pub tokens: &'static str,
    pub total_tokens: &'static str,
    pub updated: &'static str,
    pub temperature: &'static str,
    pub thinking_level: &'static str,
    pub thinking_budget: &'static str,
    pub top_p: &'static str,
    pub top_k: &'static str,
    pub max_output_tokens: &'static str,
    pub media_resolution: &'static str,
    pub response_format: &'static str,
    pub tools: &'static str,
    pub safety_settings: &'static str,
    pub tool_label: &'static str,
    pub attachment_label: &'static str,
    pub search_label: &'static str,
    pub sources_label: &'static str,
    pub source_label: &'static str,
    pub copy: &'static str,
    pub copied: &'static str,
    pub search_placeholder: &'static str,
    pub prev_match: &'static str,
    pub next_match: &'static str,
    pub expand_thoughts: &'static str,
    pub collapse_thoughts: &'static str,
    pub filter_all: &'static str,
    pub filter_user: &'static str,
    pub filter_model: &'static str,
    pub toggle_theme: &'static str,
    pub light_theme: &'static str,
    pub dark_theme: &'static str,
    pub print: &'static str,
    pub turn_rail_aria: &'static str,
    pub turn_prefix: &'static str,
}

impl ExportStrings {
    pub fn for_language(lang: ExportLanguage) -> Self {
        match lang {
            ExportLanguage::En => Self {
                lang_code: "en",
                user: "User",
                model: "Model",
                thoughts: "Thoughts",
                thought_singular: "Thought",
                response: "Response",
                system_instructions: "System instructions",
                run_settings: "Run settings",
                model_label: "Model",
                tokens: "tokens",
                total_tokens: "Total tokens",
                updated: "Updated",
                temperature: "Temperature",
                thinking_level: "Thinking level",
                thinking_budget: "Thinking budget",
                top_p: "Top P",
                top_k: "Top K",
                max_output_tokens: "Max output tokens",
                media_resolution: "Media resolution",
                response_format: "Response format",
                tools: "Tools",
                safety_settings: "Safety settings",
                tool_label: "Tool",
                attachment_label: "Attachment",
                search_label: "Search",
                sources_label: "Sources",
                source_label: "Source",
                copy: "Copy",
                copied: "Copied",
                search_placeholder: "Search in conversation...",
                prev_match: "Previous match",
                next_match: "Next match",
                expand_thoughts: "Expand all thoughts",
                collapse_thoughts: "Collapse all thoughts",
                filter_all: "All",
                filter_user: "User",
                filter_model: "Model",
                toggle_theme: "Toggle theme",
                light_theme: "Light",
                dark_theme: "Dark",
                print: "Print",
                turn_rail_aria: "Turn navigator",
                turn_prefix: "Turn",
            },
            ExportLanguage::Tr => Self {
                lang_code: "tr",
                user: "Kullanıcı",
                model: "Model",
                thoughts: "Düşünceler",
                thought_singular: "Düşünce",
                response: "Yanıt",
                system_instructions: "Sistem talimatları",
                run_settings: "Çalıştırma ayarları",
                model_label: "Model",
                tokens: "token",
                total_tokens: "Toplam token",
                updated: "Güncellendi",
                temperature: "Sıcaklık",
                thinking_level: "Düşünme düzeyi",
                thinking_budget: "Düşünme bütçesi",
                top_p: "Top P",
                top_k: "Top K",
                max_output_tokens: "Maks. çıktı tokeni",
                media_resolution: "Medya çözünürlüğü",
                response_format: "Yanıt biçimi",
                tools: "Araçlar",
                safety_settings: "Güvenlik ayarları",
                tool_label: "Araç",
                attachment_label: "Ek",
                search_label: "Arama",
                sources_label: "Kaynaklar",
                source_label: "Kaynak",
                copy: "Kopyala",
                copied: "Kopyalandı",
                search_placeholder: "Sohbette ara...",
                prev_match: "Önceki eşleşme",
                next_match: "Sonraki eşleşme",
                expand_thoughts: "Tüm düşünceleri aç",
                collapse_thoughts: "Tüm düşünceleri kapat",
                filter_all: "Tümü",
                filter_user: "Kullanıcı",
                filter_model: "Model",
                toggle_theme: "Tema değiştir",
                light_theme: "Açık",
                dark_theme: "Koyu",
                print: "Yazdır",
                turn_rail_aria: "Tur gezgini",
                turn_prefix: "Tur",
            },
        }
    }
}

/// Filters conversation turns by 1-based inclusive turn range (with safe clamping) and role filter.
pub fn filtered_turns<'a>(
    conv: &'a NormalizedConversation,
    opts: &ExportOptions,
) -> Vec<&'a NormalizedTurn> {
    if conv.turns.is_empty() {
        return Vec::new();
    }
    let max_turn = conv.turns.len() as u32;
    let start_clamped = opts.turn_start.map(|v| v.clamp(1, max_turn));
    let end_clamped = opts.turn_end.map(|v| v.clamp(1, max_turn));
    let (start, end) = match (start_clamped, end_clamped) {
        (Some(s), Some(e)) => {
            if s <= e {
                (s, e)
            } else {
                (e, s)
            }
        }
        (Some(s), None) => (s, max_turn),
        (None, Some(e)) => (1, e),
        (None, None) => (1, max_turn),
    };

    conv.turns
        .iter()
        .enumerate()
        .filter(|(idx, turn)| {
            let turn_num = (*idx as u32) + 1;
            if turn_num < start || turn_num > end {
                return false;
            }
            match opts.role_filter {
                ExportRoleFilter::All => true,
                ExportRoleFilter::User => turn.role == TurnRole::User,
                ExportRoleFilter::Model => turn.role == TurnRole::Model,
            }
        })
        .map(|(_, turn)| turn)
        .collect()
}

/// Returns the human-friendly display name for a conversation's model, preferring
/// `run_settings.model_display_name`, then `conv.model_display_name`, then formatting `model_id`.
pub fn display_model_name(conv: &NormalizedConversation) -> Option<String> {
    if let Some(name) = conv
        .run_settings
        .as_ref()
        .and_then(|rs| rs.model_display_name.as_ref())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        return Some(name.to_string());
    }
    if let Some(name) = conv
        .model_display_name
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        return Some(name.to_string());
    }
    let raw_id = conv
        .model_id
        .as_deref()
        .or_else(|| conv.run_settings.as_ref().and_then(|rs| rs.model.as_deref()))?;
    let formatted = display_name_for_model(raw_id);
    (!formatted.is_empty()).then_some(formatted)
}

fn normalize_enum_key(raw: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase();
    let stripped = trimmed
        .strip_prefix("harm_category_")
        .or_else(|| trimmed.strip_prefix("block_"))
        .or_else(|| trimmed.strip_prefix("thinking_level_"))
        .or_else(|| trimmed.strip_prefix("thinking_"))
        .or_else(|| trimmed.strip_prefix("media_resolution_"))
        .unwrap_or(&trimmed);
    stripped.replace([' ', '-'], "_")
}

fn localize_thinking_level(raw: &str, lang: ExportLanguage) -> String {
    if lang == ExportLanguage::En {
        return raw.to_string();
    }
    match normalize_enum_key(raw).as_str() {
        "minimal" => "Minimal".into(),
        "low" => "Düşük".into(),
        "medium" => "Orta".into(),
        "high" => "Yüksek".into(),
        "off" => "Kapalı".into(),
        "none" => "Yok".into(),
        _ => raw.to_string(),
    }
}

fn localize_media_resolution(raw: &str, lang: ExportLanguage) -> String {
    if lang == ExportLanguage::En {
        return raw.to_string();
    }
    match normalize_enum_key(raw).as_str() {
        "default" | "unspecified" => "Varsayılan".into(),
        "low" => "Düşük".into(),
        "medium" => "Orta".into(),
        "high" => "Yüksek".into(),
        _ => raw.to_string(),
    }
}

fn localize_tool_label(key: &str, fallback: &str, lang: ExportLanguage) -> String {
    if lang == ExportLanguage::En {
        return fallback.to_string();
    }
    match key {
        "structured_outputs" => "Yapılandırılmış çıktılar".into(),
        "code_execution" => "Kod çalıştırma".into(),
        "function_calling" => "Fonksiyon çağırma".into(),
        "web_search" => "Web Araması ile temellendirme".into(),
        "maps_grounding" => "Haritalar ile temellendirme".into(),
        "url_context" => "URL bağlamı".into(),
        _ => fallback.to_string(),
    }
}

fn localize_safety_label(raw: &str, lang: ExportLanguage) -> String {
    if lang == ExportLanguage::En {
        return raw.to_string();
    }
    match normalize_enum_key(raw).as_str() {
        "harassment" => "Taciz".into(),
        "hate_speech" => "Nefret söylemi".into(),
        "sexually_explicit" => "Cinsel içerik".into(),
        "dangerous_content" => "Tehlikeli içerik".into(),
        "civic_integrity" => "Toplumsal bütünlük".into(),
        "off" => "Kapalı".into(),
        "none" => "Yok".into(),
        "only_high" => "Yalnızca yüksek".into(),
        "medium_and_above" => "Orta ve üzeri".into(),
        "low_and_above" => "Düşük ve üzeri".into(),
        _ => raw.to_string(),
    }
}

/// Collects all present Run Settings fields as localized `(label, value)` pairs.
pub fn collect_run_setting_items(
    rs: &NormalizedRunSettings,
    strings: &ExportStrings,
) -> Vec<(String, String)> {
    let lang = if strings.lang_code == "tr" {
        ExportLanguage::Tr
    } else {
        ExportLanguage::En
    };
    let mut items = Vec::new();
    if let Some(t) = rs.temperature {
        items.push((strings.temperature.to_string(), format!("{t}")));
    }
    if let Some(ref lvl) = rs.thinking_level {
        items.push((
            strings.thinking_level.to_string(),
            localize_thinking_level(lvl, lang),
        ));
    }
    if let Some(budget) = rs.thinking_budget {
        items.push((
            strings.thinking_budget.to_string(),
            format!("{budget} {}", strings.tokens),
        ));
    }
    if let Some(tp) = rs.top_p {
        items.push((strings.top_p.to_string(), format!("{tp}")));
    }
    if let Some(tk) = rs.top_k {
        items.push((strings.top_k.to_string(), format!("{tk}")));
    }
    if let Some(max_out) = rs.max_output_tokens {
        items.push((strings.max_output_tokens.to_string(), format!("{max_out}")));
    }
    if let Some(ref media) = rs.media_resolution {
        items.push((
            strings.media_resolution.to_string(),
            localize_media_resolution(media, lang),
        ));
    }
    if let Some(ref mime) = rs.response_mime_type {
        items.push((strings.response_format.to_string(), mime.clone()));
    }
    let active_tools: Vec<String> = rs
        .tools
        .iter()
        .filter(|t| t.enabled)
        .map(|t| localize_tool_label(&t.key, &t.label, lang))
        .collect();
    if !active_tools.is_empty() {
        items.push((strings.tools.to_string(), active_tools.join(", ")));
    }
    if !rs.safety_settings.is_empty() {
        let safety_list: Vec<String> = rs
            .safety_settings
            .iter()
            .map(|s| {
                format!(
                    "{}: {}",
                    localize_safety_label(&s.category, lang),
                    localize_safety_label(&s.threshold, lang)
                )
            })
            .collect();
        items.push((strings.safety_settings.to_string(), safety_list.join(", ")));
    }
    items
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
