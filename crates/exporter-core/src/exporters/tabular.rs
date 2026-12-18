use crate::error::Result;
use crate::exporters::{
    ExportOptions, ExportRoleFilter, ExportStrings, JsonExportVariant, collect_run_setting_items,
    display_model_name, filtered_turns,
};
use crate::schema::{NormalizedConversation, TurnRole};
use serde_json::json;

pub fn render_txt(conv: &NormalizedConversation, opts: &ExportOptions) -> String {
    let strings = ExportStrings::for_language(opts.language);
    let model_name = display_model_name(conv);
    let turns = filtered_turns(conv, opts);
    let mut out = String::with_capacity(4096);
    out.push_str(&conv.title);
    out.push('\n');
    out.push_str(&"=".repeat(conv.title.chars().count().clamp(8, 72)));
    out.push('\n');

    if let Some(ref model) = model_name {
        out.push_str(&format!("{}: {model}\n", strings.model_label));
    }
    if opts.include_timestamps_and_tokens {
        if let Some(tokens) = conv.total_tokens {
            out.push_str(&format!("{}: {tokens}\n", strings.total_tokens));
        }
        if let Some(ref ts) = conv.updated_at {
            out.push_str(&format!("{}: {ts}\n", strings.updated));
        }
    }
    out.push('\n');

    if opts.include_run_settings {
        if let Some(ref si) = conv.system_instruction {
            out.push_str(&format!("[{}]\n", strings.system_instructions));
            out.push_str(si.trim());
            out.push_str("\n\n");
        }
        if let Some(ref rs) = conv.run_settings {
            let items = collect_run_setting_items(rs, &strings);
            if !items.is_empty() {
                out.push_str(&format!("[{}]\n", strings.run_settings));
                for (label, value) in items {
                    out.push_str(&format!("{label}: {value}\n"));
                }
                out.push('\n');
            }
        }
    }

    for turn in turns {
        let role = match turn.role {
            TurnRole::User => strings.user,
            TurnRole::Model => strings.model,
        };
        if opts.include_timestamps_and_tokens {
            if let Some(ref ts) = turn.timestamp {
                out.push_str(&format!("[{role}] ({ts})\n"));
            } else {
                out.push_str(&format!("[{role}]\n"));
            }
        } else {
            out.push_str(&format!("[{role}]\n"));
        }
        if opts.include_thoughts && !turn.thought_blocks.is_empty() {
            out.push_str(&format!("--- {} ---\n", strings.thoughts));
            out.push_str(&turn.thought_blocks.join("\n\n"));
            out.push_str(&format!("\n--- {} ---\n", strings.response));
        }
        out.push_str(&turn.to_markdown(false));
        out.push_str("\n\n");
    }

    out
}

pub fn render_json(
    conv: &NormalizedConversation,
    raw_json: Option<&[u8]>,
    opts: &ExportOptions,
) -> Result<Vec<u8>> {
    if opts.json_variant == JsonExportVariant::OriginalRaw {
        if let Some(raw) = raw_json {
            // Re-format cleanly if valid JSON, otherwise return exact bytes
            if let Ok(val) = serde_json::from_slice::<serde_json::Value>(raw) {
                return Ok(serde_json::to_vec_pretty(&val)?);
            }
            return Ok(raw.to_vec());
        }
    }

    let has_filter = opts.role_filter != ExportRoleFilter::All
        || opts.turn_start.is_some()
        || opts.turn_end.is_some();

    if has_filter || conv.model_display_name.is_none() {
        let mut cloned = conv.clone();
        if cloned.model_display_name.is_none() {
            cloned.model_display_name = display_model_name(conv);
        }
        if has_filter {
            cloned.turns = filtered_turns(conv, opts).into_iter().cloned().collect();
        }
        return Ok(serde_json::to_vec_pretty(&cloned)?);
    }

    Ok(serde_json::to_vec_pretty(conv)?)
}

pub fn render_jsonl(conv: &NormalizedConversation, opts: &ExportOptions) -> Result<String> {
    let model_name = display_model_name(conv);
    let turns = filtered_turns(conv, opts);
    let mut lines = String::with_capacity(4096);
    for turn in turns {
        let role = match turn.role {
            TurnRole::User => "user",
            TurnRole::Model => "model",
        };
        let mut obj = json!({
            "conversation_title": conv.title,
            "turn_index": turn.turn_index,
            "role": role,
            "content": turn.to_markdown(false),
        });
        if opts.include_thoughts && !turn.thought_blocks.is_empty() {
            obj["thoughts"] = json!(turn.thought_blocks.join("\n\n"));
        }
        if opts.include_timestamps_and_tokens {
            if let Some(ref ts) = turn.timestamp {
                obj["timestamp"] = json!(ts);
            }
            if let Some(tc) = turn.token_count {
                obj["token_count"] = json!(tc);
            }
        }
        if let Some(ref model) = conv.model_id {
            obj["model"] = json!(model);
        }
        if let Some(ref display) = model_name {
            obj["model_display_name"] = json!(display);
        }
        lines.push_str(&serde_json::to_string(&obj)?);
        lines.push('\n');
    }
    Ok(lines)
}

pub fn render_csv(conv: &NormalizedConversation, opts: &ExportOptions) -> Result<Vec<u8>> {
    let model_name = display_model_name(conv).unwrap_or_default();
    let turns = filtered_turns(conv, opts);
    let mut wtr = csv::Writer::from_writer(Vec::new());
    wtr.write_record([
        "turn_index",
        "role",
        "model_display_name",
        "timestamp",
        "token_count",
        "thoughts",
        "content",
    ])?;
    for turn in turns {
        let role = match turn.role {
            TurnRole::User => "user",
            TurnRole::Model => "model",
        };
        let ts = if opts.include_timestamps_and_tokens {
            turn.timestamp.as_deref().unwrap_or("")
        } else {
            ""
        };
        let tc = if opts.include_timestamps_and_tokens {
            turn.token_count.map(|v| v.to_string()).unwrap_or_default()
        } else {
            String::new()
        };
        let thoughts = if opts.include_thoughts {
            turn.thought_blocks.join("\n\n")
        } else {
            String::new()
        };
        let content = turn.to_markdown(false);
        wtr.write_record([
            &turn.turn_index.to_string(),
            role,
            &model_name,
            ts,
            &tc,
            &thoughts,
            &content,
        ])?;
    }
    wtr.flush()?;
    Ok(wtr.into_inner().map_err(|e| e.into_error())?)
}
