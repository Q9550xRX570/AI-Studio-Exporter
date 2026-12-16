use clap::{Parser, ValueEnum};
use exporter_core::db::LibraryDb;
use exporter_core::exporters::{
    ExportFormat, ExportOptions, ExportTheme, JsonExportVariant, batch_export_to_dir,
    batch_export_to_zip,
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
