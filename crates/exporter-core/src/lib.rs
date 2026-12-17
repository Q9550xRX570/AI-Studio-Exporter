pub mod db;
pub mod error;
pub mod exporters;
pub mod importer;
pub mod mapping;
pub mod markdown;
pub mod models;
pub mod search;
pub mod schema;

#[cfg(test)]
mod tests {
    use crate::db::{ImportItemOutcome, LibraryDb, SortOrder};
    use crate::exporters::{
        ExportFormat, ExportOptions, ExportTheme, JsonExportVariant, batch_export_to_dir,
        batch_export_to_zip, export_conversation_to_bytes,
    };
    use crate::importer::import_paths_into_db;
    use crate::mapping::UiMode;
    use crate::schema::parse_ai_studio_backup;
    use crate::search::{find_in_conversation, search_all_conversations};
    use serde_json::json;
    use std::io::Write;
    use std::time::Instant;
    use tempfile::TempDir;

    fn neutral_full_backup_bytes() -> Vec<u8> {
        let payload = json!({
            "runSettings": {
                "temperature": 0.7,
                "model": "models/sample-model-alpha",
                "topP": 0.95,
                "topK": 40,
                "maxOutputTokens": 4096,
                "enableCodeExecution": true,
                "enableSearchAsATool": true,
                "enableBrowseAsATool": false,
                "thinkingLevel": "HIGH",
                "safetySettings": [
                    { "category": "HARM_CATEGORY_HATE_SPEECH", "threshold": "BLOCK_NONE" }
                ]
            },
            "systemInstruction": {
                "parts": [
                    { "text": "Answer concisely with reproducible examples." }
                ]
            },
            "chunkedPrompt": {
                "chunks": [
                    {
                        "role": "user",
                        "driveDocument": { "id": "doc-sample-001" },
                        "createTime": "2026-01-10T09:00:00Z",
                        "tokenCount": 120
                    },
                    {
                        "role": "user",
                        "text": "Explain Rust ownership and show a Turkish UTF-8 example: ağaç, güneş, şehir.",
                        "createTime": "2026-01-10T09:00:01Z",
                        "tokenCount": 24
                    },
                    {
                        "role": "model",
                        "isThought": true,
                        "text": "Outline borrowing rules clearly before presenting the snippet.",
                        "parts": [
                            { "text": "Outline borrowing rules clearly before presenting the snippet.", "thought": true }
                        ],
                        "createTime": "2026-01-10T09:00:02Z",
                        "tokenCount": 48
                    },
                    {
                        "role": "model",
                        "text": "Ownership ensures memory safety without a garbage collector.\n\n```rust\nfn main() {\n    let city = String::from(\"İstanbul\");\n    println!(\"{city}\");\n}\n```",
                        "finishReason": "STOP",
                        "createTime": "2026-01-10T09:00:04Z",
                        "tokenCount": 140,
                        "grounding": {
                            "webSearchQueries": ["rust ownership guide"],
                            "groundingSources": [
                                { "referenceNumber": 1, "uri": "https://example.org/rust", "title": "Example Rust Docs" }
                            ]
                        }
                    }
                ]
            }
        });
        serde_json::to_vec(&payload).unwrap()
    }

    fn neutral_minimal_backup_bytes() -> Vec<u8> {
        let payload = json!({
            "chunkedPrompt": {
                "chunks": [
                    { "role": "user", "text": "Minimal prompt without optional fields." },
                    { "role": "model", "text": "Minimal reply without timestamps or run settings." }
                ]
            }
        });
        serde_json::to_vec(&payload).unwrap()
    }

    #[test]
    fn test_parse_full_and_minimal_extensionless_backups() {
        let full = parse_ai_studio_backup(&neutral_full_backup_bytes(), Some("Rust_Ownership_Notes")).unwrap();
        assert_eq!(full.title, "Rust Ownership Notes");
        assert_eq!(full.model_id.as_deref(), Some("sample-model-alpha"));
        assert_eq!(full.turns.len(), 2); // consecutive user chunks merged, consecutive thought+answer model chunks merged
        assert_eq!(full.turns[1].thought_blocks.len(), 1);
        assert_eq!(full.total_tokens, Some(332));

        let minimal = parse_ai_studio_backup(&neutral_minimal_backup_bytes(), Some("Minimal_Chat")).unwrap();
        assert_eq!(minimal.title, "Minimal Chat");
        assert!(minimal.model_id.is_none());
        assert!(minimal.total_tokens.is_none());
        assert!(minimal.run_settings.is_none());
        assert!(minimal.created_at.is_none());
        assert!(minimal.turns[0].timestamp.is_none());
        assert!(minimal.turns[1].thought_blocks.is_empty());
    }

    #[test]
    fn test_import_folder_zip_dedup_projects_and_search() {
        let dir = TempDir::new().unwrap();
        // Extensionless backup file
        let f1 = dir.path().join("Sample_Extensionless_Backup");
        std::fs::write(&f1, neutral_full_backup_bytes()).unwrap();
        // Non-JSON binary file that should be ignored safely
        let bin = dir.path().join("ignored.bin");
        std::fs::write(&bin, [0u8, 159, 146, 150]).unwrap();
        // ZIP containing both a duplicate and a new minimal backup
        let zip_path = dir.path().join("takeout_archive.zip");
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("Google AI Studio/Sample_Extensionless_Backup", opts).unwrap();
            zw.write_all(&neutral_full_backup_bytes()).unwrap();
            zw.start_file("Google AI Studio/Minimal_Backup", opts).unwrap();
            zw.write_all(&neutral_minimal_backup_bytes()).unwrap();
            zw.finish().unwrap();
        }

        let mut db = LibraryDb::open_in_memory().unwrap();
        let summary = import_paths_into_db(&mut db, &[dir.path()], None, |_| {}).unwrap();
        assert_eq!(summary.imported, 2);
        assert_eq!(summary.duplicates_skipped, 1);
        assert_eq!(summary.ignored_non_backups, 1);

        // Project creation, moving conversation in, deleting project returns conversation to main list
        let project = db.create_project("Research Archive").unwrap();
        let conv_id = &summary.imported_ids[0];
        db.move_conversation_to_project(conv_id, Some(&project.id)).unwrap();
        let snap1 = db.list_sidebar(SortOrder::Recent).unwrap();
        assert_eq!(snap1.projects[0].conversations.len(), 1);
        assert_eq!(snap1.ungrouped_conversations.len(), 1);

        db.delete_project(&project.id).unwrap();
        let snap2 = db.list_sidebar(SortOrder::Recent).unwrap();
        assert!(snap2.projects.is_empty());
        assert_eq!(snap2.ungrouped_conversations.len(), 2);

        // FTS5 global search + Turkish-aware in-conversation search
        let hits = search_all_conversations(&db, "ownership", 20).unwrap();
        assert!(!hits.is_empty());
        let find_tr = find_in_conversation(&db, conv_id, "istanbul").unwrap();
        assert_eq!(find_tr.total_matches, 1);
    }

    #[test]
    fn test_all_8_export_formats_including_typst_pdf() {
        let raw = neutral_full_backup_bytes();
        let conv = parse_ai_studio_backup(&raw, Some("All_Formats_Test")).unwrap();

        let formats = [
            ExportFormat::Html,
            ExportFormat::Pdf,
            ExportFormat::Markdown,
            ExportFormat::Txt,
            ExportFormat::Json,
            ExportFormat::Docx,
            ExportFormat::Jsonl,
            ExportFormat::Csv,
        ];

        for fmt in formats {
            let opts = ExportOptions {
                format: fmt,
                theme: ExportTheme::AiStudioDark,
                include_thoughts: true,
                include_run_settings: true,
                include_timestamps_and_tokens: true,
                json_variant: JsonExportVariant::NormalizedPretty,
            };
            let bytes = export_conversation_to_bytes(&conv, Some(&raw), &opts).unwrap();
            assert!(!bytes.is_empty(), "format {:?} produced empty output", fmt);
            match fmt {
                ExportFormat::Pdf => assert!(bytes.starts_with(b"%PDF-"), "PDF header missing"),
                ExportFormat::Docx => assert!(bytes.starts_with(b"PK\x03\x04"), "DOCX zip header missing"),
                ExportFormat::Html => {
                    let s = String::from_utf8(bytes).unwrap();
                    assert!(s.contains("<!doctype html>"));
                    assert!(!s.contains("fonts.googleapis.com"));
                }
                _ => {}
            }
        }

        // Batch directory + ZIP export check
        let mut db = LibraryDb::open_in_memory().unwrap();
        let outcome = db.insert_conversation(&conv, &raw, None).unwrap();
        let id = match outcome {
            ImportItemOutcome::Imported(id) => id,
            _ => panic!("expected imported"),
        };
        let out_dir = TempDir::new().unwrap();
        let res_dir = batch_export_to_dir(
            &db,
            std::slice::from_ref(&id),
            out_dir.path().join("batch"),
            &ExportOptions {
                format: ExportFormat::Markdown,
                ..Default::default()
            },
            |_| {},
        )
        .unwrap();
        assert_eq!(res_dir.exported_count, 1);

        let res_zip = batch_export_to_zip(
            &db,
            std::slice::from_ref(&id),
            out_dir.path().join("batch.zip"),
            &ExportOptions {
                format: ExportFormat::Pdf,
                ..Default::default()
            },
            |_| {},
        )
        .unwrap();
        assert_eq!(res_zip.exported_count, 1);
    }

    #[test]
    fn test_500_turn_pagination_and_pdf_benchmark() {
        let mut chunks = Vec::with_capacity(500);
        for i in 0..250 {
            chunks.push(json!({
                "role": "user",
                "text": format!("Synthetic turn {i}: evaluate pagination throughput and Turkish text (çğıöşü).")
            }));
            chunks.push(json!({
                "role": "model",
                "text": format!("Synthetic response {i} with structured markdown and code.\n\n```rust\nlet turn_{i} = {i} * 2;\n```")
            }));
        }
        let raw = serde_json::to_vec(&json!({ "chunkedPrompt": { "chunks": chunks } })).unwrap();
        let conv = parse_ai_studio_backup(&raw, Some("Stress_500_Turns")).unwrap();
        assert_eq!(conv.turns.len(), 500);

        let mut db = LibraryDb::open_in_memory().unwrap();
        let id = match db.insert_conversation(&conv, &raw, None).unwrap() {
            ImportItemOutcome::Imported(id) => id,
            _ => panic!("expected imported"),
        };

        let t0 = Instant::now();
        let window = db.get_turn_window(&id, UiMode::AiStudio, 240, 25).unwrap();
        let elapsed_window = t0.elapsed();
        assert_eq!(window.len(), 25);
        assert_eq!(window[0].turn_index, 240);
        println!("500-turn window query (25 turns @ offset 240): {:?}", elapsed_window);

        let t1 = Instant::now();
        let pdf_bytes = export_conversation_to_bytes(
            &conv,
            None,
            &ExportOptions {
                format: ExportFormat::Pdf,
                theme: ExportTheme::PrintClean,
                ..Default::default()
            },
        )
        .unwrap();
        let elapsed_pdf = t1.elapsed();
        assert!(pdf_bytes.starts_with(b"%PDF-"));
        assert!(pdf_bytes.len() > 20_000);
        println!(
            "500-turn embedded Typst PDF generated ({} bytes) in {:?}",
            pdf_bytes.len(),
            elapsed_pdf
        );
    }

    #[test]
    fn test_streaming_parts_concatenation_without_midword_splits() {
        let payload = json!({
            "runSettings": {
                "model": "models/gemini-4-argon",
                "thinkingLevel": "THINKING_HIGH"
            },
            "chunkedPrompt": {
                "chunks": [
                    {
                        "role": "user",
                        "parts": [
                            { "text": "Birinci " },
                            { "text": "parça" }
                        ]
                    },
                    {
                        "role": "user",
                        "text": "İkinci ayrı chunk."
                    },
                    {
                        "role": "model",
                        "isThought": true,
                        "parts": [
                            { "text": "Ön", "thought": true },
                            { "text": "ce dü", "thought": true },
                            { "text": "şünelim.", "thought": true }
                        ]
                    },
                    {
                        "role": "model",
                        "parts": [
                            { "text": "Aç" },
                            { "text": "ıkçası " },
                            { "text": "**1. \"" },
                            { "text": "Öncü\"**" },
                            { "text": " ve S" },
                            { "text": "öylediğin harika." }
                        ]
                    }
                ]
            }
        });
        let raw = serde_json::to_vec(&payload).unwrap();
        let conv = parse_ai_studio_backup(&raw, Some("Streaming_Parts_Test")).unwrap();
        assert_eq!(conv.turns.len(), 2);

        // Two distinct user chunks should be separated by "\n\n", while parts within a chunk join directly
        let user_md = conv.turns[0].to_markdown(false);
        assert_eq!(user_md, "Birinci parça\n\nİkinci ayrı chunk.");

        // Streaming thought parts inside one chunk join directly into a single thought block
        assert_eq!(conv.turns[1].thought_blocks, vec!["Önce düşünelim."]);

        // Streaming answer parts inside one chunk join directly without breaking words or bold syntax
        let model_md = conv.turns[1].to_markdown(false);
        assert_eq!(
            model_md,
            "Açıkçası **1. \"Öncü\"** ve Söylediğin harika."
        );
        assert!(!model_md.contains("Aç\n\nıkçası"));
        assert!(!model_md.contains("S\n\nöylediğin"));

        // Verify Markdown -> HTML renders the bold span intact
        let vm = crate::mapping::map_turn_for_mode(&conv.turns[1], UiMode::AiStudio);
        let html = match &vm.blocks[0] {
            crate::mapping::MappedBlockVm::MarkdownHtml { html, .. } => html.as_str(),
            other => panic!("expected MarkdownHtml, got {other:?}"),
        };
        assert!(
            html.contains("<strong>1. &quot;Öncü&quot;</strong>")
                || html.contains("<strong>1. \"Öncü\"</strong>"),
            "bold formatting broke in HTML: {html}"
        );
    }

    #[test]
    fn test_model_catalog_and_enum_label_formatting() {
        use crate::models::display_name_for_model;
        use crate::schema::format_enum_label;

        assert_eq!(display_name_for_model("gemini-4-argon"), "Gemini 4 Argon");
        assert_eq!(
            display_name_for_model("models/gemini-4-argon"),
            "Gemini 4 Argon"
        );
        assert_eq!(
            display_name_for_model("gemini-3-flash-preview"),
            "Gemini 3 Flash Preview"
        );
        assert_eq!(
            display_name_for_model("gemini-2.5-flash-lite"),
            "Gemini 2.5 Flash-Lite"
        );
        assert_eq!(
            display_name_for_model("gemma-3-27b-it"),
            "Gemma 3 27B IT"
        );
        assert_eq!(
            display_name_for_model("learnlm-2.0-flash-experimental"),
            "LearnLM 2.0 Flash Experimental"
        );
        assert_eq!(
            display_name_for_model("models/gemini-5-krypton-flash-lite-preview"),
            "Gemini 5 Krypton Flash-Lite Preview"
        );

        assert_eq!(format_enum_label("THINKING_HIGH"), "High");
        assert_eq!(format_enum_label("THINKING_LEVEL_MINIMAL"), "Minimal");
        assert_eq!(format_enum_label("HARM_CATEGORY_HATE_SPEECH"), "Hate speech");
        assert_eq!(format_enum_label("BLOCK_NONE"), "None");
        assert_eq!(format_enum_label("MEDIA_RESOLUTION_MEDIUM"), "Medium");
    }

    #[test]
    fn test_sqlite_user_version_auto_repair_migration() {
        let dir = TempDir::new().unwrap();
        let db_path = dir.path().join("legacy_library.sqlite3");

        let raw_payload = json!({
            "runSettings": {
                "model": "models/gemini-4-argon",
                "thinkingLevel": "THINKING_HIGH",
                "enableSearchAsATool": true
            },
            "chunkedPrompt": {
                "chunks": [
                    { "role": "user", "text": "Kısa bir özet yazar mısın?" },
                    {
                        "role": "model",
                        "parts": [
                            { "text": "Aç" },
                            { "text": "ıkçası " },
                            { "text": "**1. \"" },
                            { "text": "Öncü\"**" }
                        ]
                    }
                ]
            }
        });
        let raw_bytes = serde_json::to_vec(&raw_payload).unwrap();

        // First insert normally, then simulate a corrupted v0 database with broken split text & custom title
        let conv_id = {
            let mut db = LibraryDb::open(&db_path).unwrap();
            let parsed = parse_ai_studio_backup(&raw_bytes, Some("Legacy_Chat")).unwrap();
            let id = match db.insert_conversation(&parsed, &raw_bytes, None).unwrap() {
                ImportItemOutcome::Imported(id) => id,
                _ => panic!("expected imported"),
            };
            db.rename_conversation(&id, "Kullanıcının Özel Başlığı").unwrap();
            id
        };

        // Corrupt the stored turn payload & plain_text and reset user_version to 0
        {
            let conn = rusqlite::Connection::open(&db_path).unwrap();
            let broken_turn = json!({
                "turn_index": 1,
                "role": "model",
                "thought_blocks": [],
                "content_blocks": [{ "kind": "markdown_text", "text": "Aç\n\nıkçası \n\n**1. \"\n\nÖncü\"**" }],
                "token_count": null,
                "timestamp": null,
                "finish_reason": null,
                "estimated_height": 120
            });
            conn.execute(
                "UPDATE turns SET payload_json = ?1, plain_text = ?2 WHERE conversation_id = ?3 AND turn_index = 1",
                rusqlite::params![broken_turn.to_string(), "Aç\n\nıkçası", conv_id],
            )
            .unwrap();
            conn.execute(
                "UPDATE turns_fts SET plain_text = ?1 WHERE conversation_id = ?2 AND turn_index = 1",
                rusqlite::params!["Aç\n\nıkçası", conv_id],
            )
            .unwrap();
            conn.execute_batch("PRAGMA user_version = 0;").unwrap();
        }

        // Reopen with LibraryDb::open -> must automatically repair from raw_json_zstd and bump user_version = 1
        let reopened = LibraryDb::open(&db_path).unwrap();
        let meta = reopened.get_conversation_meta(&conv_id).unwrap();
        assert_eq!(meta.title, "Kullanıcının Özel Başlığı");
        assert_eq!(meta.model_id.as_deref(), Some("gemini-4-argon"));
        assert_eq!(meta.model_display_name.as_deref(), Some("Gemini 4 Argon"));
        let rs = meta.run_settings.expect("run_settings should be present");
        assert_eq!(rs.model_display_name.as_deref(), Some("Gemini 4 Argon"));
        assert_eq!(rs.thinking_level.as_deref(), Some("High"));

        let repaired_md = reopened.get_turn_markdown(&conv_id, 1, false).unwrap();
        assert_eq!(repaired_md, "Açıkçası **1. \"Öncü\"**");

        // FTS5 index must also be repaired so searching the stitched word succeeds
        let hits = search_all_conversations(&reopened, "Açıkçası", 10).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].conversation_id, conv_id);

        // Confirm PRAGMA user_version == 1
        let conn = rusqlite::Connection::open(&db_path).unwrap();
        let ver: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(ver, 1);
    }

    #[test]
    fn test_android_content_uri_filename_and_bytes_import() {
        use crate::importer::{ImportSummary, filename_from_uri_or_path, import_bytes_into_summary};

        assert_eq!(
            filename_from_uri_or_path(
                "content://com.android.externalstorage.documents/document/primary%3ADownload%2FMy%20AI%20Chat"
            ),
            "My AI Chat"
        );
        assert_eq!(
            filename_from_uri_or_path(
                "content://com.android.providers.downloads.documents/document/raw%3A%2Fstorage%2Femulated%2F0%2FDownload%2FSohbet_%C4%B0stanbul"
            ),
            "Sohbet_İstanbul"
        );

        let mut db = LibraryDb::open_in_memory().unwrap();
        let mut summary = ImportSummary::default();
        let mut processed = 0usize;

        // Direct single JSON backup bytes (as read from Android content:// URI)
        import_bytes_into_summary(
            &mut db,
            "My AI Chat",
            &neutral_full_backup_bytes(),
            None,
            &mut summary,
            &mut processed,
            &mut |_| {},
        );
        assert_eq!(summary.imported, 1);
        assert_eq!(summary.imported_ids.len(), 1);
        assert_eq!(summary.duplicates_skipped, 0);

        // ZIP archive bytes containing 1 duplicate + 1 new backup
        let mut zip_buf = Vec::new();
        {
            let cursor = std::io::Cursor::new(&mut zip_buf);
            let mut zw = zip::ZipWriter::new(cursor);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("Google AI Studio/Full_Dup", opts).unwrap();
            zw.write_all(&neutral_full_backup_bytes()).unwrap();
            zw.start_file("Google AI Studio/Minimal_New", opts).unwrap();
            zw.write_all(&neutral_minimal_backup_bytes()).unwrap();
            zw.finish().unwrap();
        }
        import_bytes_into_summary(
            &mut db,
            "archive.zip",
            &zip_buf,
            None,
            &mut summary,
            &mut processed,
            &mut |_| {},
        );
        assert_eq!(summary.imported, 2);
        assert_eq!(summary.duplicates_skipped, 1);
        assert!(summary.errors.is_empty());
    }
}
