//! Single source of truth for mapping normalized Google AI Studio conversation data
//! onto both the AI Studio UI mode and the Antigravity UI mode.
//!
//! Strict rule: Never fabricate missing fields (timestamps, token counts, tool calls,
//! model names, or run settings). If a field is absent in the export, it maps to `None`
//! or an empty list so the UI renders nothing for that slot.

use crate::markdown::{render_code_block_html, render_markdown_to_safe_html};
use crate::schema::{ContentBlock, GroundingSource, NormalizedTurn, TurnRole};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiMode {
    Antigravity,
    AiStudio,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThoughtSectionVm {
    /// Mode-specific label: "Thought process" in Antigravity, "Thoughts" in AI Studio.
    pub label: String,
    pub collapsed_by_default: bool,
    pub html: String,
    pub plain_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MappedBlockVm {
    MarkdownHtml {
        html: String,
        plain_text: String,
    },
    /// In AI Studio mode: rendered as executable code + output card.
    /// In Antigravity mode: mapped to an Antigravity tool-execution row.
    CodeExecution {
        title: String,
        language: Option<String>,
        code_html: String,
        output_text: Option<String>,
        outcome: Option<String>,
    },
    /// Rendered only if the export genuinely contains a functionCall / functionResponse.
    ToolCall {
        name: String,
        args_json: Option<String>,
        response_json: Option<String>,
    },
    Attachment {
        attachment_type: String,
        label: String,
        mime_type: Option<String>,
    },
    /// Clean search source list without any Google "G" trademark icon.
    GroundingSources {
        queries: Vec<String>,
        sources: Vec<GroundingSource>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MappedTurnVm {
    pub turn_index: u32,
    pub role: TurnRole,
    pub mode: UiMode,
    pub thought: Option<ThoughtSectionVm>,
    pub blocks: Vec<MappedBlockVm>,
    pub timestamp: Option<String>,
    pub token_count: Option<u64>,
    pub estimated_height: u32,
}

pub fn map_turn_for_mode(turn: &NormalizedTurn, mode: UiMode) -> MappedTurnVm {
    let thought = if turn.thought_blocks.is_empty() {
        None
    } else {
        let combined = turn.thought_blocks.join("\n\n");
        let label = match mode {
            UiMode::Antigravity => "Thought".to_string(),
            UiMode::AiStudio => "Thoughts".to_string(),
        };
        Some(ThoughtSectionVm {
            label,
            collapsed_by_default: true,
            html: render_markdown_to_safe_html(&combined),
            plain_text: combined,
        })
    };

    let mut blocks = Vec::with_capacity(turn.content_blocks.len());
    for (idx, block) in turn.content_blocks.iter().enumerate() {
        match block {
            ContentBlock::MarkdownText { text } => {
                blocks.push(MappedBlockVm::MarkdownHtml {
                    html: render_markdown_to_safe_html(text),
                    plain_text: text.clone(),
                });
            }
            ContentBlock::CodeExecution {
                language,
                code,
                output,
                outcome,
            } => {
                let lang = language.as_deref().unwrap_or("python");
                let title = match mode {
                    UiMode::Antigravity => format!("Ran {lang} snippet"),
                    UiMode::AiStudio => format!("Code execution ({lang})"),
                };
                blocks.push(MappedBlockVm::CodeExecution {
                    title,
                    language: language.clone(),
                    code_html: render_code_block_html(lang, code, 1000 + idx),
                    output_text: output.clone(),
                    outcome: outcome.clone(),
                });
            }
            ContentBlock::ToolCall {
                name,
                args_json,
                response_json,
            } => {
                blocks.push(MappedBlockVm::ToolCall {
                    name: name.clone(),
                    args_json: args_json.clone(),
                    response_json: response_json.clone(),
                });
            }
            ContentBlock::AttachmentRef {
                attachment_type,
                id,
                mime_type,
                label,
            } => {
                let display = label
                    .clone()
                    .or_else(|| id.clone())
                    .unwrap_or_else(|| attachment_type.clone());
                blocks.push(MappedBlockVm::Attachment {
                    attachment_type: attachment_type.clone(),
                    label: display,
                    mime_type: mime_type.clone(),
                });
            }
            ContentBlock::Grounding { queries, sources } => {
                blocks.push(MappedBlockVm::GroundingSources {
                    queries: queries.clone(),
                    sources: sources.clone(),
                });
            }
        }
    }

    MappedTurnVm {
        turn_index: turn.turn_index,
        role: turn.role,
        mode,
        thought,
        blocks,
        timestamp: turn.timestamp.clone(),
        token_count: turn.token_count,
        estimated_height: turn.estimated_height,
    }
}
