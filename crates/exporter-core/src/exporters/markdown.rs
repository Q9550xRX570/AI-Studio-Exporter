use crate::exporters::{
    ExportOptions, ExportStrings, collect_run_setting_items, display_model_name, filtered_turns,
};
use crate::schema::{NormalizedConversation, TurnRole};

pub fn render_markdown(conv: &NormalizedConversation, opts: &ExportOptions) -> String {
    let strings = ExportStrings::for_language(opts.language);
    let model_name = display_model_name(conv);
    let turns = filtered_turns(conv, opts);
    let mut out = String::with_capacity(4096);

    if opts.include_run_settings || opts.include_timestamps_and_tokens {
        out.push_str("---\n");
        out.push_str(&format!(
            "title: \"{}\"\n",
            conv.title.replace('"', "\\\"")
        ));
        if let Some(ref model) = model_name {
            out.push_str(&format!("model: \"{}\"\n", model.replace('"', "\\\"")));
        }
        if let Some(ref model_id) = conv.model_id {
            out.push_str(&format!("model_id: \"{}\"\n", model_id.replace('"', "\\\"")));
        }
        if opts.include_timestamps_and_tokens {
            if let Some(tokens) = conv.total_tokens {
                out.push_str(&format!("total_tokens: {tokens}\n"));
            }
            if let Some(ref updated) = conv.updated_at {
                out.push_str(&format!("updated_at: \"{updated}\"\n"));
            }
        }
        if opts.include_run_settings {
            if let Some(ref rs) = conv.run_settings {
                if let Some(temp) = rs.temperature {
                    out.push_str(&format!("temperature: {temp}\n"));
                }
                if let Some(ref lvl) = rs.thinking_level {
                    out.push_str(&format!("thinking_level: \"{lvl}\"\n"));
                }
                if let Some(budget) = rs.thinking_budget {
                    out.push_str(&format!("thinking_budget: {budget}\n"));
                }
                if let Some(tp) = rs.top_p {
                    out.push_str(&format!("top_p: {tp}\n"));
                }
                if let Some(tk) = rs.top_k {
                    out.push_str(&format!("top_k: {tk}\n"));
                }
                if let Some(max_out) = rs.max_output_tokens {
                    out.push_str(&format!("max_output_tokens: {max_out}\n"));
                }
                if let Some(ref media) = rs.media_resolution {
                    out.push_str(&format!("media_resolution: \"{media}\"\n"));
                }
                if let Some(ref mime) = rs.response_mime_type {
                    out.push_str(&format!("response_mime_type: \"{mime}\"\n"));
                }
            }
        }
        out.push_str("---\n\n");
    }

    out.push_str(&format!("# {}\n\n", conv.title));

    if opts.include_run_settings {
        if let Some(ref si) = conv.system_instruction {
            out.push_str(&format!("## {}\n\n", strings.system_instructions));
            out.push_str(si.trim());
            out.push_str("\n\n---\n\n");
        }
        if let Some(ref rs) = conv.run_settings {
            let items = collect_run_setting_items(rs, &strings);
            if !items.is_empty() {
                out.push_str(&format!("## {}\n\n", strings.run_settings));
                for (label, value) in items {
                    out.push_str(&format!("- **{label}:** {value}\n"));
                }
                out.push_str("\n---\n\n");
            }
        }
    }

    for turn in turns {
        let role_header = match turn.role {
            TurnRole::User => strings.user,
            TurnRole::Model => strings.model,
        };
        if opts.include_timestamps_and_tokens {
            if let Some(ref ts) = turn.timestamp {
                out.push_str(&format!("## {role_header} ({ts})\n\n"));
            } else {
                out.push_str(&format!("## {role_header}\n\n"));
            }
        } else {
            out.push_str(&format!("## {role_header}\n\n"));
        }
        if opts.include_thoughts && !turn.thought_blocks.is_empty() {
            out.push_str(&format!(
                "<details>\n<summary>{}</summary>\n\n",
                strings.thoughts
            ));
            for (idx, t) in turn.thought_blocks.iter().enumerate() {
                if idx > 0 {
                    out.push_str("\n\n");
                }
                out.push_str(t.trim());
            }
            out.push_str("\n\n</details>\n\n");
        }
        out.push_str(&turn.to_markdown(false));
        out.push_str("\n\n---\n\n");
    }

    out
}
