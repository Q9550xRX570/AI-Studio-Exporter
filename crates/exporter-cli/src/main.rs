use clap::{Parser, ValueEnum};
use exporter_core::db::LibraryDb;
use exporter_core::exporters::{
    ExportFormat, ExportLanguage, ExportOptions, ExportRoleFilter, ExportTheme, JsonExportVariant,
    batch_export_to_dir, batch_export_to_zip,
};
use exporter_core::importer::import_paths_into_db;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliFormat {
    Html,
    Pdf,
    Md,
    Txt,
    Json,
    Docx,
    Jsonl,
    Csv,
}

impl From<CliFormat> for ExportFormat {
    fn from(value: CliFormat) -> Self {
        match value {
            CliFormat::Html => ExportFormat::Html,
            CliFormat::Pdf => ExportFormat::Pdf,
            CliFormat::Md => ExportFormat::Markdown,
            CliFormat::Txt => ExportFormat::Txt,
            CliFormat::Json => ExportFormat::Json,
            CliFormat::Docx => ExportFormat::Docx,
            CliFormat::Jsonl => ExportFormat::Jsonl,
            CliFormat::Csv => ExportFormat::Csv,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliTheme {
    AntigravityDark,
    AiStudioDark,
    AiStudioLight,
    PrintClean,
}

impl From<CliTheme> for ExportTheme {
    fn from(value: CliTheme) -> Self {
        match value {
            CliTheme::AntigravityDark => ExportTheme::AntigravityDark,
            CliTheme::AiStudioDark => ExportTheme::AiStudioDark,
            CliTheme::AiStudioLight => ExportTheme::AiStudioLight,
            CliTheme::PrintClean => ExportTheme::PrintClean,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliLang {
    En,
    Tr,
}

impl From<CliLang> for ExportLanguage {
    fn from(value: CliLang) -> Self {
        match value {
            CliLang::En => ExportLanguage::En,
            CliLang::Tr => ExportLanguage::Tr,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliRole {
    All,
    User,
    Model,
}

impl From<CliRole> for ExportRoleFilter {
    fn from(value: CliRole) -> Self {
        match value {
            CliRole::All => ExportRoleFilter::All,
            CliRole::User => ExportRoleFilter::User,
            CliRole::Model => ExportRoleFilter::Model,
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "ai-studio-exporter-cli",
    about = "Convert extensionless Google AI Studio JSON backups into HTML, PDF, Markdown, TXT, JSON, DOCX, JSONL, or CSV."
)]
struct Cli {
    /// Input files (extensionless JSON backups), directories, or .zip archives
    #[arg(required = true)]
    inputs: Vec<PathBuf>,

    /// Target output directory (or .zip path if --zip is passed)
    #[arg(short, long)]
    output: PathBuf,

    /// Target export format
    #[arg(short, long, value_enum, default_value_t = CliFormat::Html)]
    format: CliFormat,

    /// Theme for HTML / PDF exports
    #[arg(short, long, value_enum, default_value_t = CliTheme::AiStudioDark)]
    theme: CliTheme,

    /// Output language for labels and interactive HTML reader UI
    #[arg(long, value_enum, default_value_t = CliLang::En)]
    lang: CliLang,

    /// Optional 1-based inclusive starting turn number
    #[arg(long)]
    from_turn: Option<u32>,

    /// Optional 1-based inclusive ending turn number
    #[arg(long)]
    to_turn: Option<u32>,

    /// Role filter for exported turns
    #[arg(long, value_enum, default_value_t = CliRole::All)]
    role: CliRole,

    /// Exclude Thoughts sections from output
    #[arg(long, default_value_t = false)]
    no_thoughts: bool,

    /// Bundle batch export into a single .zip archive
    #[arg(long, default_value_t = false)]
    zip: bool,
}

fn main() {
    let cli = Cli::parse();
    let mut db = LibraryDb::open_in_memory().expect("failed to open temporary SQLite db");
    let summary = import_paths_into_db(&mut db, &cli.inputs, None, |_| {})
        .expect("failed to import backup files");

    if summary.imported_ids.is_empty() {
        eprintln!(
            "No valid Google AI Studio backups found (ignored: {}, errors: {}).",
            summary.ignored_non_backups,
            summary.errors.len()
        );
        std::process::exit(1);
    }

    let opts = ExportOptions {
        format: cli.format.into(),
        theme: cli.theme.into(),
        include_thoughts: !cli.no_thoughts,
        include_run_settings: true,
        include_timestamps_and_tokens: true,
        json_variant: JsonExportVariant::NormalizedPretty,
        language: cli.lang.into(),
        role_filter: cli.role.into(),
        turn_start: cli.from_turn,
        turn_end: cli.to_turn,
    };

    let res = if cli.zip {
        batch_export_to_zip(&db, &summary.imported_ids, &cli.output, &opts, |_| {})
    } else {
        batch_export_to_dir(&db, &summary.imported_ids, &cli.output, &opts, |_| {})
    }
    .expect("export failed");

    println!(
        "Exported {} conversation(s) to {} (errors: {}).",
        res.exported_count,
        cli.output.display(),
        res.errors.len()
    );
}
