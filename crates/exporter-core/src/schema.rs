use crate::error::{ExporterError, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TurnRole {
    User,
    Model,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolState {
    pub key: String,
    pub label: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetySetting {
    pub category: String,
    pub threshold: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedRunSettings {
    pub model: Option<String>,
    #[serde(default)]
    pub model_display_name: Option<String>,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub top_k: Option<i64>,
    pub max_output_tokens: Option<i64>,
    pub thinking_level: Option<String>,
    pub thinking_budget: Option<i64>,
    pub response_mime_type: Option<String>,
    pub media_resolution: Option<String>,
    pub tools: Vec<ToolState>,
    pub safety_settings: Vec<SafetySetting>,
}

impl NormalizedRunSettings {
    pub fn is_empty(&self) -> bool {
        self.model.is_none()
            && self.temperature.is_none()
            && self.top_p.is_none()
            && self.top_k.is_none()
            && self.max_output_tokens.is_none()
            && self.thinking_level.is_none()
            && self.thinking_budget.is_none()
            && self.response_mime_type.is_none()
            && self.media_resolution.is_none()
            && self.tools.iter().all(|t| !t.enabled)
            && self.safety_settings.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroundingSource {
    pub title: String,
    pub uri: String,
    pub reference_number: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ContentBlock {
    MarkdownText {
        text: String,
    },
    CodeExecution {
        language: Option<String>,
        code: String,
        output: Option<String>,
        outcome: Option<String>,
    },
    ToolCall {
        name: String,
        args_json: Option<String>,
        response_json: Option<String>,
    },
    AttachmentRef {
        attachment_type: String,
        id: Option<String>,
        mime_type: Option<String>,
        label: Option<String>,
    },
    Grounding {
        queries: Vec<String>,
        sources: Vec<GroundingSource>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedTurn {
    pub turn_index: u32,
    pub role: TurnRole,
    pub thought_blocks: Vec<String>,
    pub content_blocks: Vec<ContentBlock>,
    pub token_count: Option<u64>,
    pub timestamp: Option<String>,
    pub finish_reason: Option<String>,
    pub estimated_height: u32,
}

impl NormalizedTurn {
    /// Extracts clean plain text for FTS5 indexing and search.
    pub fn searchable_text(&self) -> String {
        let mut out = String::new();
        for t in &self.thought_blocks {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(t);
        }
        for b in &self.content_blocks {
            match b {
                ContentBlock::MarkdownText { text } => {
                    if !out.is_empty() {
                        out.push('\n');
                    }
                    out.push_str(text);
                }
                ContentBlock::CodeExecution { code, output, .. } => {
                    out.push('\n');
                    out.push_str(code);
                    if let Some(o) = output {
                        out.push('\n');
                        out.push_str(o);
                    }
                }
                ContentBlock::ToolCall {
                    name,
                    args_json,
                    response_json,
                } => {
                    out.push('\n');
                    out.push_str(name);
                    if let Some(a) = args_json {
                        out.push(' ');
                        out.push_str(a);
                    }
                    if let Some(r) = response_json {
                        out.push(' ');
                        out.push_str(r);
                    }
                }
                ContentBlock::AttachmentRef {
                    attachment_type,
                    label,
                    ..
                } => {
                    out.push('\n');
                    out.push_str(attachment_type);
                    if let Some(l) = label {
                        out.push(' ');
                        out.push_str(l);
                    }
                }
                ContentBlock::Grounding { queries, sources } => {
                    for q in queries {
                        out.push('\n');
                        out.push_str(q);
                    }
                    for s in sources {
                        out.push('\n');
                        out.push_str(&s.title);
                    }
                }
            }
        }
        out
    }

    /// Exports this turn as clean Markdown (for per-turn Copy as Markdown).
    pub fn to_markdown(&self, include_thoughts: bool) -> String {
        let mut md = String::new();
        if include_thoughts && !self.thought_blocks.is_empty() {
            md.push_str("<details>\n<summary>Thoughts</summary>\n\n");
            for (idx, t) in self.thought_blocks.iter().enumerate() {
                if idx > 0 {
                    md.push_str("\n\n");
                }
                md.push_str(t.trim());
            }
            md.push_str("\n\n</details>\n\n");
        }
        for b in &self.content_blocks {
            match b {
                ContentBlock::MarkdownText { text } => {
                    if !md.is_empty() && !md.ends_with("\n\n") {
                        md.push_str("\n\n");
                    }
                    md.push_str(text.trim_end());
                }
                ContentBlock::CodeExecution {
                    language,
                    code,
                    output,
                    ..
                } => {
                    let lang = language.as_deref().unwrap_or("");
                    md.push_str(&format!("\n\n```{lang}\n{}\n```\n", code.trim_end()));
                    if let Some(o) = output {
                        md.push_str(&format!("\n```text\n{}\n```\n", o.trim_end()));
                    }
                }
                ContentBlock::ToolCall {
                    name,
                    args_json,
                    response_json,
                } => {
                    md.push_str(&format!("\n\n**Tool:** `{name}`\n"));
                    if let Some(a) = args_json {
                        md.push_str(&format!("\n```json\n{a}\n```\n"));
                    }
                    if let Some(r) = response_json {
                        md.push_str(&format!("\n```json\n{r}\n```\n"));
                    }
                }
                ContentBlock::AttachmentRef {
                    attachment_type,
                    id,
                    mime_type,
                    label,
                } => {
                    let display = label
                        .as_deref()
                        .or(id.as_deref())
                        .unwrap_or(attachment_type.as_str());
                    if let Some(mt) = mime_type {
                        md.push_str(&format!("\n\n> Attachment ({attachment_type}, {mt}): `{display}`\n"));
                    } else {
                        md.push_str(&format!("\n\n> Attachment ({attachment_type}): `{display}`\n"));
                    }
                }
                ContentBlock::Grounding { queries, sources } => {
                    if !queries.is_empty() {
                        md.push_str("\n\n**Search queries:** ");
                        md.push_str(&queries.join(", "));
                        md.push('\n');
                    }
                    if !sources.is_empty() {
                        md.push_str("\n**Sources:**\n");
                        for s in sources {
                            md.push_str(&format!("- [{}]({})\n", s.title, s.uri));
                        }
                    }
                }
            }
        }
        md.trim().to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedConversation {
    pub sha256: String,
    pub title: String,
    pub source_filename: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub model_id: Option<String>,
    #[serde(default)]
    pub model_display_name: Option<String>,
    pub total_tokens: Option<u64>,
    pub system_instruction: Option<String>,
    pub run_settings: Option<NormalizedRunSettings>,
    pub turns: Vec<NormalizedTurn>,
}

/// Fast magic-byte check to reject binary files before parsing JSON.
pub fn looks_like_json_object(bytes: &[u8]) -> bool {
    let trimmed = bytes
        .iter()
        .skip_while(|b| b.is_ascii_whitespace() || **b == 0xEF || **b == 0xBB || **b == 0xBF);
    matches!(trimmed.take(1).next(), Some(b'{'))
}

pub fn compute_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

fn clean_model_id(raw: &str) -> String {
    raw.strip_prefix("models/").unwrap_or(raw).trim().to_string()
}

fn extract_system_instruction(root: &Value) -> Option<String> {
    let si = root.get("systemInstruction")?;
    if let Some(s) = si.as_str() {
        let t = s.trim();
        return (!t.is_empty()).then(|| t.to_string());
    }
    if let Some(obj) = si.as_object() {
        if let Some(t) = obj.get("text").and_then(Value::as_str) {
            let trimmed = t.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
        if let Some(parts) = obj.get("parts").and_then(Value::as_array) {
            let joined: Vec<&str> = parts
                .iter()
                .filter_map(|p| p.get("text").and_then(Value::as_str))
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            if !joined.is_empty() {
                return Some(joined.join("\n\n"));
            }
        }
    }
    None
}

fn parse_run_settings(root: &Value) -> Option<NormalizedRunSettings> {
    let rs = root.get("runSettings")?.as_object()?;
    let model = rs
        .get("model")
        .and_then(Value::as_str)
        .map(clean_model_id)
        .filter(|s| !s.is_empty());
    let model_display_name = model
        .as_deref()
        .map(crate::models::display_name_for_model)
        .filter(|s| !s.is_empty());
    let temperature = rs.get("temperature").and_then(Value::as_f64);
    let top_p = rs.get("topP").and_then(Value::as_f64);
    let top_k = rs.get("topK").and_then(Value::as_i64);
    let max_output_tokens = rs.get("maxOutputTokens").and_then(Value::as_i64);
    let response_mime_type = rs
        .get("responseMimeType")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let media_resolution = rs
        .get("mediaResolution")
        .and_then(Value::as_str)
        .map(format_enum_label)
        .filter(|s| !s.is_empty());

    let thinking_level = rs
        .get("thinkingLevel")
        .and_then(Value::as_str)
        .or_else(|| {
            rs.get("thinkingConfig")
                .and_then(|tc| tc.get("thinkingLevel"))
                .and_then(Value::as_str)
        })
        .map(format_enum_label)
        .filter(|s| !s.is_empty());

    let thinking_budget = rs
        .get("thinkingBudget")
        .and_then(Value::as_i64)
        .or_else(|| {
            rs.get("thinkingConfig")
                .and_then(|tc| tc.get("thinkingBudget"))
                .and_then(Value::as_i64)
        })
        .filter(|&v| v >= 0);

    let mut tools = Vec::new();
    if let Some(enabled) = rs.get("enableStructuredOutput").and_then(Value::as_bool) {
        tools.push(ToolState {
            key: "structured_outputs".into(),
            label: "Structured outputs".into(),
            enabled,
        });
    } else if rs.get("responseSchema").is_some() {
        tools.push(ToolState {
            key: "structured_outputs".into(),
            label: "Structured outputs".into(),
            enabled: true,
        });
    }
    if let Some(enabled) = rs.get("enableCodeExecution").and_then(Value::as_bool) {
        tools.push(ToolState {
            key: "code_execution".into(),
            label: "Code execution".into(),
            enabled,
        });
    }
    if let Some(enabled) = rs.get("functionDeclarations").map(|v| {
        v.as_array().map(|a| !a.is_empty()).unwrap_or(false)
    }) {
        tools.push(ToolState {
            key: "function_calling".into(),
            label: "Function calling".into(),
            enabled,
        });
    }
    if let Some(enabled) = rs.get("enableSearchAsATool").and_then(Value::as_bool) {
        tools.push(ToolState {
            key: "web_search".into(),
            label: "Grounding with Web Search".into(),
            enabled,
        });
    }
    if let Some(enabled) = rs.get("enableGoogleMaps").and_then(Value::as_bool) {
        tools.push(ToolState {
            key: "maps_grounding".into(),
            label: "Grounding with Maps".into(),
            enabled,
        });
    }
    if let Some(enabled) = rs.get("enableBrowseAsATool").and_then(Value::as_bool) {
        tools.push(ToolState {
            key: "url_context".into(),
            label: "URL context".into(),
            enabled,
        });
    }

    let mut safety_settings = Vec::new();
    if let Some(arr) = rs.get("safetySettings").and_then(Value::as_array) {
        for item in arr {
            if let (Some(cat), Some(thr)) = (
                item.get("category").and_then(Value::as_str),
                item.get("threshold").and_then(Value::as_str),
            ) {
                safety_settings.push(SafetySetting {
                    category: format_enum_label(cat),
                    threshold: format_enum_label(thr),
                });
            }
        }
    }

    let settings = NormalizedRunSettings {
        model,
        model_display_name,
        temperature,
        top_p,
        top_k,
        max_output_tokens,
        thinking_level,
        thinking_budget,
        response_mime_type,
        media_resolution,
        tools,
        safety_settings,
    };

    (!settings.is_empty()).then_some(settings)
}

pub fn format_enum_label(raw: &str) -> String {
    let trimmed = raw.trim();
    let cleaned = trimmed
        .strip_prefix("HARM_CATEGORY_")
        .or_else(|| trimmed.strip_prefix("BLOCK_"))
        .or_else(|| trimmed.strip_prefix("THINKING_LEVEL_"))
        .or_else(|| trimmed.strip_prefix("THINKING_"))
        .or_else(|| trimmed.strip_prefix("MEDIA_RESOLUTION_"))
        .unwrap_or(trimmed);
    let lower = cleaned.to_lowercase().replace('_', " ");
    let mut chars = lower.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

fn parse_grounding(val: &Value) -> Option<ContentBlock> {
    let obj = val.as_object()?;
    let queries: Vec<String> = obj
        .get("webSearchQueries")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default();

    let mut sources = Vec::new();
    if let Some(arr) = obj.get("groundingSources").and_then(Value::as_array) {
        for item in arr {
            if let Some(uri) = item.get("uri").and_then(Value::as_str) {
                let title = item
                    .get("title")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(uri)
                    .to_string();
                let reference_number = item
                    .get("referenceNumber")
                    .and_then(Value::as_u64)
                    .map(|n| n as u32);
                sources.push(GroundingSource {
                    title,
                    uri: uri.to_string(),
                    reference_number,
                });
            }
        }
    } else if let Some(arr) = obj.get("groundingChunks").and_then(Value::as_array) {
        for (idx, item) in arr.iter().enumerate() {
            if let Some(web) = item.get("web").and_then(Value::as_object) {
                if let Some(uri) = web.get("uri").and_then(Value::as_str) {
                    let title = web
                        .get("title")
                        .and_then(Value::as_str)
                        .unwrap_or(uri)
                        .to_string();
                    sources.push(GroundingSource {
                        title,
                        uri: uri.to_string(),
                        reference_number: Some((idx + 1) as u32),
                    });
                }
            }
        }
    }

    if queries.is_empty() && sources.is_empty() {
        None
    } else {
        Some(ContentBlock::Grounding { queries, sources })
    }
}

fn estimate_turn_height(turn: &NormalizedTurn) -> u32 {
    let mut chars = 0usize;
    let mut lines = 0usize;
    let mut code_blocks = 0usize;
    for b in &turn.content_blocks {
        match b {
            ContentBlock::MarkdownText { text } => {
                chars += text.len();
                lines += text.lines().count();
                code_blocks += text.matches("```").count() / 2;
            }
            ContentBlock::CodeExecution { code, output, .. } => {
                lines += code.lines().count() + 4;
                if let Some(o) = output {
                    lines += o.lines().count() + 2;
                }
            }
            ContentBlock::ToolCall { .. } => {
                lines += 4;
            }
            ContentBlock::AttachmentRef { .. } => {
                lines += 2;
            }
            ContentBlock::Grounding { sources, .. } => {
                lines += 2 + sources.len().min(6);
            }
        }
    }
    let wrapped_lines = lines.max(chars / 82 + 1);
    let thought_header = if turn.thought_blocks.is_empty() { 0 } else { 42 };
    let base = if turn.role == TurnRole::User { 56 } else { 72 };
    let est = base + thought_header + wrapped_lines * 23 + code_blocks * 44;
    est.clamp(56, 3600) as u32
}

fn extract_chunk_into_turn(chunk: &Value, turn: &mut NormalizedTurn) {
    let is_thought_chunk = chunk
        .get("isThought")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    if let Some(tc) = chunk.get("tokenCount").and_then(Value::as_u64) {
        turn.token_count = Some(turn.token_count.unwrap_or(0) + tc);
    }
    if let Some(ts) = chunk
        .get("createTime")
        .or_else(|| chunk.get("timestamp"))
        .and_then(Value::as_str)
    {
        turn.timestamp = Some(ts.to_string());
    }
    if let Some(fr) = chunk.get("finishReason").and_then(Value::as_str) {
        turn.finish_reason = Some(fr.to_string());
    }

    // Attachments on top-level chunk (verified against real Google AI Studio exports)
    if let Some(doc) = chunk.get("driveDocument").and_then(Value::as_object) {
        turn.content_blocks.push(ContentBlock::AttachmentRef {
            attachment_type: "document".into(),
            id: doc.get("id").and_then(Value::as_str).map(ToString::to_string),
            mime_type: doc
                .get("mimeType")
                .and_then(Value::as_str)
                .map(ToString::to_string),
            label: doc
                .get("name")
                .or_else(|| doc.get("title"))
                .and_then(Value::as_str)
                .map(ToString::to_string),
        });
    }
    if let Some(img) = chunk.get("driveImage").and_then(Value::as_object) {
        turn.content_blocks.push(ContentBlock::AttachmentRef {
            attachment_type: "image".into(),
            id: img.get("id").and_then(Value::as_str).map(ToString::to_string),
            mime_type: img
                .get("mimeType")
                .and_then(Value::as_str)
                .map(ToString::to_string),
            label: img
                .get("name")
                .and_then(Value::as_str)
                .map(ToString::to_string),
        });
    }
    if let Some(inline) = chunk.get("inlineData").and_then(Value::as_object) {
        turn.content_blocks.push(ContentBlock::AttachmentRef {
            attachment_type: "inline_data".into(),
            id: None,
            mime_type: inline
                .get("mimeType")
                .and_then(Value::as_str)
                .map(ToString::to_string),
            label: inline
                .get("displayName")
                .and_then(Value::as_str)
                .map(ToString::to_string),
        });
    }

    // Handle parts[] when present; avoid duplicating top-level text if parts already carries it.
    // Consecutive text parts inside a single chunk are SSE stream tokens and MUST be concatenated
    // directly with push_str (no separator). Only separate chunks receive "\n\n" via push_or_append_markdown.
    let mut handled_parts_text = false;
    if let Some(parts) = chunk.get("parts").and_then(Value::as_array) {
        let mut chunk_answer_buf = String::new();
        let mut chunk_thought_buf = String::new();

        for part in parts {
            let part_is_thought = is_thought_chunk
                || part.get("thought").and_then(Value::as_bool).unwrap_or(false);
            if let Some(text) = part.get("text").and_then(Value::as_str) {
                if !text.is_empty() {
                    handled_parts_text = true;
                    if part_is_thought {
                        chunk_thought_buf.push_str(text);
                    } else {
                        chunk_answer_buf.push_str(text);
                    }
                }
            }

            let has_non_text_block = part
                .get("executableCode")
                .and_then(Value::as_object)
                .is_some()
                || part
                    .get("codeExecutionResult")
                    .and_then(Value::as_object)
                    .is_some()
                || part
                    .get("functionCall")
                    .and_then(Value::as_object)
                    .is_some()
                || part
                    .get("functionResponse")
                    .and_then(Value::as_object)
                    .is_some()
                || part
                    .get("inlineData")
                    .and_then(Value::as_object)
                    .is_some();

            if has_non_text_block && !chunk_answer_buf.is_empty() {
                push_or_append_markdown(&mut turn.content_blocks, &chunk_answer_buf);
                chunk_answer_buf.clear();
            }

            if let Some(exec) = part.get("executableCode").and_then(Value::as_object) {
                if let Some(code) = exec.get("code").and_then(Value::as_str) {
                    turn.content_blocks.push(ContentBlock::CodeExecution {
                        language: exec
                            .get("language")
                            .and_then(Value::as_str)
                            .map(|s| s.to_lowercase()),
                        code: code.to_string(),
                        output: None,
                        outcome: None,
                    });
                }
            }
            if let Some(res) = part.get("codeExecutionResult").and_then(Value::as_object) {
                let output = res
                    .get("output")
                    .and_then(Value::as_str)
                    .map(ToString::to_string);
                let outcome = res
                    .get("outcome")
                    .and_then(Value::as_str)
                    .map(ToString::to_string);
                if let Some(ContentBlock::CodeExecution {
                    output: prev_out,
                    outcome: prev_outcome,
                    ..
                }) = turn.content_blocks.last_mut()
                {
                    *prev_out = output;
                    *prev_outcome = outcome;
                } else if let Some(out_text) = output {
                    turn.content_blocks.push(ContentBlock::CodeExecution {
                        language: Some("text".into()),
                        code: String::new(),
                        output: Some(out_text),
                        outcome,
                    });
                }
            }
            if let Some(fc) = part.get("functionCall").and_then(Value::as_object) {
                let name = fc
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("function_call")
                    .to_string();
                let args_json = fc
                    .get("args")
                    .and_then(|v| serde_json::to_string_pretty(v).ok());
                turn.content_blocks.push(ContentBlock::ToolCall {
                    name,
                    args_json,
                    response_json: None,
                });
            }
            if let Some(fr) = part.get("functionResponse").and_then(Value::as_object) {
                let name = fr
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("function_response")
                    .to_string();
                let resp_json = fr
                    .get("response")
                    .and_then(|v| serde_json::to_string_pretty(v).ok());
                if let Some(ContentBlock::ToolCall {
                    name: prev_name,
                    response_json,
                    ..
                }) = turn.content_blocks.last_mut()
                {
                    if *prev_name == name && response_json.is_none() {
                        *response_json = resp_json;
                        continue;
                    }
                }
                turn.content_blocks.push(ContentBlock::ToolCall {
                    name,
                    args_json: None,
                    response_json: resp_json,
                });
            }
            if let Some(inline) = part.get("inlineData").and_then(Value::as_object) {
                turn.content_blocks.push(ContentBlock::AttachmentRef {
                    attachment_type: "inline_data".into(),
                    id: None,
                    mime_type: inline
                        .get("mimeType")
                        .and_then(Value::as_str)
                        .map(ToString::to_string),
                    label: None,
                });
            }
        }

        if !chunk_thought_buf.is_empty() {
            turn.thought_blocks.push(chunk_thought_buf);
        }
        if !chunk_answer_buf.is_empty() {
            push_or_append_markdown(&mut turn.content_blocks, &chunk_answer_buf);
        }
    }

    if !handled_parts_text {
        if let Some(text) = chunk.get("text").and_then(Value::as_str) {
            if !text.is_empty() {
                if is_thought_chunk {
                    turn.thought_blocks.push(text.to_string());
                } else {
                    push_or_append_markdown(&mut turn.content_blocks, text);
                }
            }
        }
    }

    if let Some(grounding) = chunk
        .get("grounding")
        .or_else(|| chunk.get("groundingMetadata"))
    {
        if let Some(block) = parse_grounding(grounding) {
            turn.content_blocks.push(block);
        }
    }
}

fn push_or_append_markdown(blocks: &mut Vec<ContentBlock>, text: &str) {
    if let Some(ContentBlock::MarkdownText { text: existing }) = blocks.last_mut() {
        if !existing.is_empty() && !existing.ends_with('\n') && !text.starts_with('\n') {
            existing.push_str("\n\n");
        }
        existing.push_str(text);
    } else {
        blocks.push(ContentBlock::MarkdownText {
            text: text.to_string(),
        });
    }
}

/// Parses an extensionless (or `.json`) Google AI Studio backup payload into a normalized model.
pub fn parse_ai_studio_backup(
    raw_bytes: &[u8],
    fallback_title: Option<&str>,
) -> Result<NormalizedConversation> {
    if !looks_like_json_object(raw_bytes) {
        return Err(ExporterError::InvalidFormat(
            "Input does not start with a JSON object".into(),
        ));
    }

    let root: Value = serde_json::from_slice(raw_bytes)?;
    let obj = root
        .as_object()
        .ok_or_else(|| ExporterError::InvalidFormat("Root JSON value is not an object".into()))?;

    let has_known_signature = obj.contains_key("chunkedPrompt")
        || obj.contains_key("runSettings")
        || obj.contains_key("systemInstruction")
        || obj.contains_key("contents")
        || obj.contains_key("turns");
    if !has_known_signature {
        return Err(ExporterError::InvalidFormat(
            "JSON object does not match a Google AI Studio backup schema".into(),
        ));
    }

    let sha256 = compute_sha256(raw_bytes);
    let run_settings = parse_run_settings(&root);
    let model_id = run_settings.as_ref().and_then(|rs| rs.model.clone());
    let model_display_name = run_settings
        .as_ref()
        .and_then(|rs| rs.model_display_name.clone())
        .or_else(|| {
            model_id
                .as_deref()
                .map(crate::models::display_name_for_model)
                .filter(|s| !s.is_empty())
        });
    let system_instruction = extract_system_instruction(&root);

    let mut turns: Vec<NormalizedTurn> = Vec::new();

    // Primary Google AI Studio Drive backup format: chunkedPrompt.chunks[]
    if let Some(chunks) = root
        .get("chunkedPrompt")
        .and_then(|cp| cp.get("chunks"))
        .and_then(Value::as_array)
    {
        for chunk in chunks {
            let role = match chunk.get("role").and_then(Value::as_str) {
                Some("user") => TurnRole::User,
                Some("model") | Some("assistant") => TurnRole::Model,
                _ => continue,
            };

            // Group consecutive chunks of the same role into a single logical turn
            // (e.g. driveDocument + text for user, or isThought + answer for model).
            let should_merge = turns
                .last()
                .map(|last| last.role == role)
                .unwrap_or(false);

            if !should_merge {
                turns.push(NormalizedTurn {
                    turn_index: turns.len() as u32,
                    role,
                    thought_blocks: Vec::new(),
                    content_blocks: Vec::new(),
                    token_count: None,
                    timestamp: None,
                    finish_reason: None,
                    estimated_height: 80,
                });
            }

            if let Some(current) = turns.last_mut() {
                extract_chunk_into_turn(chunk, current);
            }
        }
    } else if let Some(contents) = root.get("contents").and_then(Value::as_array) {
        // Alternative Gemini API / SDK export format: contents[]
        for item in contents {
            let role = match item.get("role").and_then(Value::as_str) {
                Some("user") => TurnRole::User,
                Some("model") | Some("assistant") => TurnRole::Model,
                _ => continue,
            };
            let mut turn = NormalizedTurn {
                turn_index: turns.len() as u32,
                role,
                thought_blocks: Vec::new(),
                content_blocks: Vec::new(),
                token_count: None,
                timestamp: None,
                finish_reason: None,
                estimated_height: 80,
            };
            extract_chunk_into_turn(item, &mut turn);
            if !turn.thought_blocks.is_empty() || !turn.content_blocks.is_empty() {
                turns.push(turn);
            }
        }
    }

    // Remove completely empty turns and re-index sequentially
    turns.retain(|t| !t.thought_blocks.is_empty() || !t.content_blocks.is_empty());
    let mut sum_tokens: u64 = 0;
    let mut any_tokens = false;
    let mut first_ts: Option<String> = None;
    let mut last_ts: Option<String> = None;

    for (idx, turn) in turns.iter_mut().enumerate() {
        turn.turn_index = idx as u32;
        turn.estimated_height = estimate_turn_height(turn);
        if let Some(tc) = turn.token_count {
            sum_tokens += tc;
            any_tokens = true;
        }
        if let Some(ref ts) = turn.timestamp {
            if first_ts.is_none() {
                first_ts = Some(ts.clone());
            }
            last_ts = Some(ts.clone());
        }
    }

    let total_tokens = root
        .get("totalTokens")
        .or_else(|| root.get("tokenCount"))
        .and_then(Value::as_u64)
        .or_else(|| any_tokens.then_some(sum_tokens));

    let json_title = root
        .get("title")
        .or_else(|| root.get("name"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let title = json_title
        .or_else(|| {
            fallback_title
                .map(|s| s.trim_end_matches(".json").replace('_', " "))
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| "Untitled Conversation".to_string());

    Ok(NormalizedConversation {
        sha256,
        title,
        source_filename: fallback_title.map(ToString::to_string),
        created_at: first_ts,
        updated_at: last_ts,
        model_id,
        model_display_name,
        total_tokens,
        system_instruction,
        run_settings,
        turns,
    })
}
