use crate::exporters::ExportOptions;
use crate::schema::{NormalizedConversation, TurnRole};

pub fn render_markdown(conv: &NormalizedConversation, opts: &ExportOptions) -> String {
    let mut out = String::with_capacity(4096);

    if opts.include_run_settings || opts.include_timestamps_and_tokens {
        out.push_str("---\n");
        out.push_str(&format!(
            "title: \"{}\"\n",
            conv.title.replace('"', "\\\"")
        ));
        if let Some(ref model) = conv.model_id {
            out.push_str(&format!("model: \"{model}\"\n"));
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
            }
        }
        out.push_str("---\n\n");
    }

    out.push_str(&format!("# {}\n\n", conv.title));

    if opts.include_run_settings {
        if let Some(ref si) = conv.system_instruction {
            out.push_str("## System Instructions\n\n");
            out.push_str(si.trim());
            out.push_str("\n\n---\n\n");
        }
    }

    for turn in &conv.turns {
        let role_header = match turn.role {
            TurnRole::User => "User",
            TurnRole::Model => "Model",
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
        out.push_str(&turn.to_markdown(opts.include_thoughts));
        out.push_str("\n\n---\n\n");
    }

    out
}
