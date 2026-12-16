use crate::error::{ExporterError, Result};
use crate::exporters::ExportOptions;
use crate::schema::{ContentBlock, NormalizedConversation, TurnRole};
use docx_rs::{Docx, Paragraph, Run, RunFonts};
use std::io::Cursor;

pub fn render_docx(conv: &NormalizedConversation, opts: &ExportOptions) -> Result<Vec<u8>> {
    let mut doc = Docx::new();

    doc = doc.add_paragraph(
        Paragraph::new().add_run(Run::new().add_text(&conv.title).bold().size(32)),
    );

    let mut meta_parts = Vec::new();
    if let Some(ref model) = conv.model_id {
        meta_parts.push(format!("Model: {model}"));
    }
    if opts.include_timestamps_and_tokens {
        if let Some(tokens) = conv.total_tokens {
            meta_parts.push(format!("{tokens} tokens"));
        }
        if let Some(ref ts) = conv.updated_at {
            meta_parts.push(ts.clone());
        }
    }
    if !meta_parts.is_empty() {
        doc = doc.add_paragraph(
            Paragraph::new().add_run(
                Run::new()
                    .add_text(meta_parts.join(" · "))
                    .size(18)
                    .color("666666"),
            ),
        );
    }

    if opts.include_run_settings {
        if let Some(ref si) = conv.system_instruction {
            doc = doc.add_paragraph(
                Paragraph::new().add_run(Run::new().add_text("System instructions").bold().size(22)),
            );
            for line in si.lines() {
                doc = doc.add_paragraph(Paragraph::new().add_run(Run::new().add_text(line).size(20)));
            }
        }
    }

    for turn in &conv.turns {
        let heading = match turn.role {
            TurnRole::User => "User",
            TurnRole::Model => "Model",
        };
        let label = if opts.include_timestamps_and_tokens {
            match &turn.timestamp {
                Some(ts) => format!("{heading} · {ts}"),
                None => heading.to_string(),
            }
        } else {
            heading.to_string()
        };
        doc = doc.add_paragraph(
            Paragraph::new().add_run(Run::new().add_text(label).bold().size(22).color("333333")),
        );

        if opts.include_thoughts && !turn.thought_blocks.is_empty() {
            doc = doc.add_paragraph(
                Paragraph::new().add_run(Run::new().add_text("Thoughts:").italic().size(19).color("666666")),
            );
            for t in &turn.thought_blocks {
                for line in t.lines() {
                    doc = doc.add_paragraph(
                        Paragraph::new().add_run(Run::new().add_text(line).italic().size(18).color("666666")),
                    );
                }
            }
        }

        for block in &turn.content_blocks {
            match block {
                ContentBlock::MarkdownText { text } => {
                    let mut in_code = false;
                    for line in text.lines() {
                        if line.trim_start().starts_with("```") {
                            in_code = !in_code;
                            continue;
                        }
                        if in_code {
                            let run = Run::new()
                                .add_text(line)
                                .size(18)
                                .fonts(RunFonts::new().ascii("Courier New").hi_ansi("Courier New"));
                            doc = doc.add_paragraph(Paragraph::new().add_run(run));
                        } else {
                            doc = doc.add_paragraph(
                                Paragraph::new().add_run(Run::new().add_text(line).size(20)),
                            );
                        }
                    }
                }
                ContentBlock::CodeExecution { code, output, .. } => {
                    for line in code.lines() {
                        let run = Run::new()
                            .add_text(line)
                            .size(18)
                            .fonts(RunFonts::new().ascii("Courier New").hi_ansi("Courier New"));
                        doc = doc.add_paragraph(Paragraph::new().add_run(run));
                    }
                    if let Some(o) = output {
                        for line in o.lines() {
                            doc = doc.add_paragraph(
                                Paragraph::new().add_run(Run::new().add_text(line).size(18).color("555555")),
                            );
                        }
                    }
                }
                ContentBlock::ToolCall { name, .. } => {
                    doc = doc.add_paragraph(
                        Paragraph::new().add_run(Run::new().add_text(format!("Tool: {name}")).size(19).color("555555")),
                    );
                }
                ContentBlock::AttachmentRef {
                    attachment_type,
                    label,
                    id,
                    ..
                } => {
                    let disp = label.as_deref().or(id.as_deref()).unwrap_or(attachment_type.as_str());
                    doc = doc.add_paragraph(
                        Paragraph::new().add_run(Run::new().add_text(format!("Attachment: {disp}")).size(19).color("555555")),
                    );
                }
                ContentBlock::Grounding { sources, .. } => {
                    for s in sources {
                        doc = doc.add_paragraph(
                            Paragraph::new().add_run(Run::new().add_text(format!("Source: {} ({})", s.title, s.uri)).size(18).color("444444")),
                        );
                    }
                }
            }
        }
    }

    let mut buf = Cursor::new(Vec::new());
    doc.build()
        .pack(&mut buf)
        .map_err(|e| ExporterError::Docx(e.to_string()))?;
    Ok(buf.into_inner())
}
