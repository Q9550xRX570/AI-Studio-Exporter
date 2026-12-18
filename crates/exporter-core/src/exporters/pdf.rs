use crate::error::{ExporterError, Result};
use crate::exporters::{
    ExportOptions, ExportStrings, ExportTheme, collect_run_setting_items, display_model_name,
    filtered_turns,
};
use crate::schema::{ContentBlock, NormalizedConversation, TurnRole};
use std::sync::OnceLock;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime};
use typst::syntax::{FileId, Source};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, World};
use typst_pdf::PdfOptions;

static FONT_REGULAR: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans.ttf");
static FONT_BOLD: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans-Bold.ttf");
static FONT_MONO: &[u8] = include_bytes!("../../assets/fonts/DejaVuSansMono.ttf");
static FONT_MONO_BOLD: &[u8] = include_bytes!("../../assets/fonts/DejaVuSansMono-Bold.ttf");

struct StaticTypstResources {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
}

static RESOURCES: OnceLock<StaticTypstResources> = OnceLock::new();

fn resources() -> &'static StaticTypstResources {
    RESOURCES.get_or_init(|| {
        let mut fonts = Vec::new();
        for data in [FONT_REGULAR, FONT_BOLD, FONT_MONO, FONT_MONO_BOLD] {
            let bytes = Bytes::new(data);
            for font in Font::iter(bytes) {
                fonts.push(font);
            }
        }
        let book = FontBook::from_fonts(&fonts);
        StaticTypstResources {
            library: LazyHash::new(Library::default()),
            book: LazyHash::new(book),
            fonts,
        }
    })
}

struct InMemoryWorld {
    main_id: FileId,
    source: Source,
    res: &'static StaticTypstResources,
}

impl InMemoryWorld {
    fn new(markup: String) -> Self {
        let source = Source::detached(markup);
        let main_id = source.id();
        Self {
            main_id,
            source,
            res: resources(),
        }
    }
}

impl World for InMemoryWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.res.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.res.book
    }

    fn main(&self) -> FileId {
        self.main_id
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main_id {
            Ok(self.source.clone())
        } else {
            Err(FileError::NotFound(id.vpath().as_rootless_path().into()))
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        Err(FileError::NotFound(id.vpath().as_rootless_path().into()))
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.res.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<i64>) -> Option<Datetime> {
        None
    }
}

/// Renders a true vector, continuously paginated PDF directly inside Rust via embedded Typst.
/// Handles arbitrarily long conversations (500+ turns) and multi-page code blocks with zero
/// WebView canvas truncation and full UTF-8 / Turkish glyph support.
pub fn render_pdf(conv: &NormalizedConversation, opts: &ExportOptions) -> Result<Vec<u8>> {
    let markup = build_typst_markup(conv, opts);
    let world = InMemoryWorld::new(markup);
    let warned = typst::compile(&world);
    let document = warned.output.map_err(|errs| {
        let msg = errs
            .into_iter()
            .map(|e| e.message.to_string())
            .collect::<Vec<_>>()
            .join("; ");
        ExporterError::Pdf(msg)
    })?;

    typst_pdf::pdf(&document, &PdfOptions::default()).map_err(|errs| {
        let msg = errs
            .into_iter()
            .map(|e| e.message.to_string())
            .collect::<Vec<_>>()
            .join("; ");
        ExporterError::Pdf(msg)
    })
}

fn build_typst_markup(conv: &NormalizedConversation, opts: &ExportOptions) -> String {
    let strings = ExportStrings::for_language(opts.language);
    let model_name = display_model_name(conv);
    let turns = filtered_turns(conv, opts);

    let (page_fill, text_fill, strong_fill, muted_fill, pill_fill, card_fill, stroke_fill) =
        match opts.theme {
            ExportTheme::AntigravityDark => (
                "#050507", "#d6d5da", "#eff0f2", "#8e8d94", "#201f24", "#121116", "#2e2d32",
            ),
            ExportTheme::AiStudioDark => (
                "#191919", "#d4d4d4", "#f0f0f0", "#9a9a9a", "#292a2c", "#1f1f1f", "#2f2f2f",
            ),
            ExportTheme::AiStudioLight => (
                "#ffffff", "#1f1f1f", "#0d0d0d", "#5f6368", "#eef0f3", "#f8f9fa", "#dadce0",
            ),
            ExportTheme::PrintClean => (
                "#ffffff", "#1a1a1a", "#000000", "#595959", "#f2f4f7", "#fafafa", "#d4d4d4",
            ),
        };

    let mut doc = String::with_capacity(16384);
    doc.push_str(&format!(
        r##"#set page(
  paper: "a4",
  margin: (x: 18mm, y: 18mm),
  fill: rgb("{page_fill}"),
  footer: context align(right, text(size: 8pt, fill: rgb("{muted_fill}"))[AI Studio Exporter · #counter(page).display("1 / 1", both: true)])
)
#set text(font: "DejaVu Sans", size: 9.8pt, fill: rgb("{text_fill}"))
#set par(leading: 0.68em, justify: false)
#show raw: set text(font: "DejaVu Sans Mono", size: 8.6pt)

#text(size: 14pt, weight: "bold", fill: rgb("{strong_fill}"))[{title}]
"##,
        page_fill = page_fill,
        muted_fill = muted_fill,
        text_fill = text_fill,
        strong_fill = strong_fill,
        title = escape_typst(&conv.title),
    ));

    let mut meta = Vec::new();
    if let Some(ref model) = model_name {
        meta.push(format!(
            "{}: {}",
            escape_typst(strings.model_label),
            escape_typst(model)
        ));
    }
    if opts.include_timestamps_and_tokens {
        if let Some(tokens) = conv.total_tokens {
            meta.push(format!("{tokens} {}", escape_typst(strings.tokens)));
        }
        if let Some(ref ts) = conv.updated_at {
            meta.push(escape_typst(ts));
        }
    }
    if !meta.is_empty() {
        doc.push_str(&format!(
            "\n#v(3pt)\n#text(size: 8.5pt, fill: rgb(\"{muted_fill}\"))[{}]\n",
            meta.join("  ·  ")
        ));
    }

    doc.push_str(&format!(
        "\n#v(6pt)\n#line(length: 100%, stroke: 0.5pt + rgb(\"{stroke_fill}\"))\n#v(10pt)\n"
    ));

    if opts.include_run_settings {
        if let Some(ref si) = conv.system_instruction {
            doc.push_str(&format!(
                "#block(width: 100%, fill: rgb(\"{card_fill}\"), stroke: 0.5pt + rgb(\"{stroke_fill}\"), radius: 6pt, inset: 9pt, breakable: true)[\n  #text(size: 8.5pt, weight: \"bold\", fill: rgb(\"{muted_fill}\"))[{}]\n  #v(4pt)\n  {}\n]\n#v(8pt)\n",
                escape_typst(strings.system_instructions),
                escape_typst(si)
            ));
        }
        if let Some(ref rs) = conv.run_settings {
            let items = collect_run_setting_items(rs, &strings);
            if !items.is_empty() {
                let summary_line = items
                    .into_iter()
                    .map(|(k, v)| format!("*{}:* {}", escape_typst(&k), escape_typst(&v)))
                    .collect::<Vec<_>>()
                    .join("  ·  ");
                doc.push_str(&format!(
                    "#block(width: 100%, fill: rgb(\"{card_fill}\"), stroke: 0.5pt + rgb(\"{stroke_fill}\"), radius: 6pt, inset: 8pt, breakable: true)[\n  #text(size: 8.5pt, weight: \"bold\", fill: rgb(\"{muted_fill}\"))[{}]\n  #v(3pt)\n  #text(size: 8.3pt, fill: rgb(\"{text_fill}\"))[{summary_line}]\n]\n#v(10pt)\n",
                    escape_typst(strings.run_settings),
                ));
            }
        }
    }

    for turn in turns {
        match turn.role {
            TurnRole::User => {
                doc.push_str("#align(right)[\n");
                doc.push_str(&format!(
                    "#block(width: 84%, fill: rgb(\"{pill_fill}\"), radius: 10pt, inset: (x: 11pt, y: 8pt), breakable: true)[\n#align(left)[\n"
                ));
                doc.push_str(&format!(
                    "#text(size: 8pt, weight: \"bold\", fill: rgb(\"{muted_fill}\"))[{}]\n#v(3pt)\n",
                    escape_typst(strings.user)
                ));
                write_turn_blocks_typst(
                    &mut doc,
                    &turn.content_blocks,
                    &strings,
                    card_fill,
                    stroke_fill,
                    muted_fill,
                );
                if opts.include_timestamps_and_tokens {
                    if let Some(ref ts) = turn.timestamp {
                        doc.push_str(&format!(
                            "\n#v(2pt)\n#text(size: 7.5pt, fill: rgb(\"{muted_fill}\"))[{}]\n",
                            escape_typst(ts)
                        ));
                    }
                }
                doc.push_str("]\n]\n]\n#v(10pt)\n");
            }
            TurnRole::Model => {
                doc.push_str(&format!(
                    "#text(size: 8pt, weight: \"bold\", fill: rgb(\"{muted_fill}\"))[{}]\n#v(3pt)\n",
                    escape_typst(strings.model)
                ));
                if opts.include_thoughts && !turn.thought_blocks.is_empty() {
                    let combined = turn.thought_blocks.join("\n\n");
                    let thought_label = match opts.theme {
                        ExportTheme::AntigravityDark => strings.thought_singular,
                        _ => strings.thoughts,
                    };
                    doc.push_str(&format!(
                        "#block(width: 100%, fill: rgb(\"{card_fill}\"), stroke: 0.5pt + rgb(\"{stroke_fill}\"), radius: 6pt, inset: 8pt, breakable: true)[\n  #text(size: 8.5pt, weight: \"bold\", fill: rgb(\"{muted_fill}\"))[{}]\n  #v(3pt)\n  #text(size: 8.8pt, fill: rgb(\"{muted_fill}\"))[{}]\n]\n#v(6pt)\n",
                        escape_typst(thought_label),
                        escape_typst(&combined)
                    ));
                }
                write_turn_blocks_typst(
                    &mut doc,
                    &turn.content_blocks,
                    &strings,
                    card_fill,
                    stroke_fill,
                    muted_fill,
                );
                if opts.include_timestamps_and_tokens {
                    if let Some(ref ts) = turn.timestamp {
                        doc.push_str(&format!(
                            "\n#v(4pt)\n#text(size: 7.8pt, fill: rgb(\"{muted_fill}\"))[{}]\n",
                            escape_typst(ts)
                        ));
                    }
                }
                doc.push_str("#v(14pt)\n");
            }
        }
    }

    doc
}

fn write_turn_blocks_typst(
    out: &mut String,
    blocks: &[ContentBlock],
    strings: &ExportStrings,
    card_fill: &str,
    stroke_fill: &str,
    muted_fill: &str,
) {
    for block in blocks {
        match block {
            ContentBlock::MarkdownText { text } => {
                render_markdown_into_typst(out, text, card_fill, stroke_fill, muted_fill);
            }
            ContentBlock::CodeExecution {
                language,
                code,
                output,
                ..
            } => {
                let lang = language.as_deref().unwrap_or("text");
                write_typst_code_block(out, lang, code, card_fill, stroke_fill, muted_fill);
                if let Some(o) = output {
                    write_typst_code_block(out, "output", o, card_fill, stroke_fill, muted_fill);
                }
            }
            ContentBlock::ToolCall {
                name,
                args_json,
                response_json,
            } => {
                out.push_str(&format!(
                    "#text(size: 8.5pt, weight: \"bold\", fill: rgb(\"{muted_fill}\"))[{}: {}]\n\n",
                    escape_typst(strings.tool_label),
                    escape_typst(name)
                ));
                if let Some(a) = args_json {
                    write_typst_code_block(out, "json", a, card_fill, stroke_fill, muted_fill);
                }
                if let Some(r) = response_json {
                    write_typst_code_block(out, "json", r, card_fill, stroke_fill, muted_fill);
                }
            }
            ContentBlock::AttachmentRef {
                attachment_type,
                id,
                label,
                ..
            } => {
                let disp = label
                    .as_deref()
                    .or(id.as_deref())
                    .unwrap_or(attachment_type.as_str());
                out.push_str(&format!(
                    "#text(size: 8.5pt, fill: rgb(\"{muted_fill}\"))[{} ({}): {}]\n\n",
                    escape_typst(strings.attachment_label),
                    escape_typst(attachment_type),
                    escape_typst(disp)
                ));
            }
            ContentBlock::Grounding { queries, sources } => {
                if !queries.is_empty() {
                    out.push_str(&format!(
                        "#text(size: 8.3pt, fill: rgb(\"{muted_fill}\"))[{}: {}]\n\n",
                        escape_typst(strings.search_label),
                        escape_typst(&queries.join(", "))
                    ));
                }
                for s in sources {
                    out.push_str(&format!(
                        "- {} (#text(size: 8pt, fill: rgb(\"{muted_fill}\"))[{}])\n",
                        escape_typst(&s.title),
                        escape_typst(&s.uri)
                    ));
                }
                out.push('\n');
            }
        }
    }
}

/// Converts Markdown text into safe Typst markup, preserving headings, bold/italic,
/// fenced code blocks (continuously breakable across pages), and paragraphs.
fn render_markdown_into_typst(
    out: &mut String,
    md: &str,
    card_fill: &str,
    stroke_fill: &str,
    muted_fill: &str,
) {
    let mut in_fence = false;
    let mut fence_lang = String::new();
    let mut fence_buf = String::new();

    for line in md.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("```") {
            if !in_fence {
                in_fence = true;
                fence_lang = rest.split_whitespace().next().unwrap_or("").to_string();
                fence_buf.clear();
            } else {
                in_fence = false;
                write_typst_code_block(
                    out,
                    &fence_lang,
                    &fence_buf,
                    card_fill,
                    stroke_fill,
                    muted_fill,
                );
            }
            continue;
        }
        if in_fence {
            fence_buf.push_str(line);
            fence_buf.push('\n');
            continue;
        }
        if trimmed.is_empty() {
            out.push('\n');
        } else if let Some(h) = trimmed.strip_prefix("### ") {
            out.push_str(&format!("#v(4pt)\n#text(size: 10.6pt, weight: \"bold\")[{}]\n\n", escape_typst(h)));
        } else if let Some(h) = trimmed.strip_prefix("## ") {
            out.push_str(&format!("#v(5pt)\n#text(size: 11.4pt, weight: \"bold\")[{}]\n\n", escape_typst(h)));
        } else if let Some(h) = trimmed.strip_prefix("# ") {
            out.push_str(&format!("#v(6pt)\n#text(size: 12.2pt, weight: \"bold\")[{}]\n\n", escape_typst(h)));
        } else {
            out.push_str(&escape_typst(line));
            out.push_str(" \\\n");
        }
    }
    if in_fence && !fence_buf.is_empty() {
        write_typst_code_block(
            out,
            &fence_lang,
            &fence_buf,
            card_fill,
            stroke_fill,
            muted_fill,
        );
    }
    out.push('\n');
}

fn write_typst_code_block(
    out: &mut String,
    lang: &str,
    code: &str,
    card_fill: &str,
    stroke_fill: &str,
    muted_fill: &str,
) {
    // Use dynamic fence length so backticks inside code never break Typst raw blocks.
    let mut fence = "```".to_string();
    while code.contains(&fence) {
        fence.push('`');
    }
    let header = if lang.is_empty() { "text" } else { lang };
    out.push_str(&format!(
        "\n#block(width: 100%, fill: rgb(\"{card_fill}\"), stroke: 0.5pt + rgb(\"{stroke_fill}\"), radius: 5pt, inset: 8pt, breakable: true)[\n  #text(size: 7.8pt, fill: rgb(\"{muted_fill}\"))[{header}]\n  #v(3pt)\n{fence}\n{code}\n{fence}\n]\n#v(6pt)\n",
        header = escape_typst(header),
        fence = fence,
        code = code.trim_end_matches('\n'),
    ));
}

fn escape_typst(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for ch in s.chars() {
        match ch {
            '\\' | '#' | '[' | ']' | '{' | '}' | '$' | '*' | '_' | '`' | '<' | '>' | '@' | '~'
            | '^' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}
