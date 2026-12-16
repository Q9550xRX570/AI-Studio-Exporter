use crate::exporters::{ExportOptions, ExportTheme};
use crate::markdown::{escape_html, render_code_block_html, render_markdown_to_safe_html};
use crate::schema::{ContentBlock, NormalizedConversation, TurnRole};

/// Generates a 100% self-contained offline HTML file matching either Antigravity Dark,
/// AI Studio Dark, AI Studio Light, or Print Clean tokens measured from the reference screenshots.
pub fn render_html(conv: &NormalizedConversation, opts: &ExportOptions) -> String {
    let (bg, surface, user_pill, text, text_strong, muted, border, code_bg, accent) =
        match opts.theme {
            ExportTheme::AntigravityDark => (
                "#050507", "#121116", "#201f24", "#d6d5da", "#eff0f2", "#69686d", "#2e2d32",
                "#18171c", "#8ab4f8",
            ),
            ExportTheme::AiStudioDark => (
                "#191919", "#1f1f1f", "#292a2c", "#d4d4d4", "#f0f0f0", "#8a8a8a", "#262626",
                "#141414", "#a8c7fa",
            ),
            ExportTheme::AiStudioLight => (
                "#ffffff", "#f8f9fa", "#eef0f3", "#1f1f1f", "#111111", "#5f6368", "#e1e3e1",
                "#f3f4f6", "#1a73e8",
            ),
            ExportTheme::PrintClean => (
                "#ffffff", "#fafafa", "#f2f4f7", "#1a1a1a", "#000000", "#595959", "#d9d9d9",
                "#f5f5f5", "#1a73e8",
            ),
        };

    let mut body = String::with_capacity(8192);
    body.push_str("<header class=\"exp-header\">");
    body.push_str(&format!("<h1>{}</h1>", escape_html(&conv.title)));

    let mut meta_items = Vec::new();
    if let Some(ref model) = conv.model_id {
        meta_items.push(format!("<span>{}</span>", escape_html(model)));
    }
    if opts.include_timestamps_and_tokens {
        if let Some(tokens) = conv.total_tokens {
            meta_items.push(format!("<span>{tokens} tokens</span>"));
        }
        if let Some(ref updated) = conv.updated_at {
            meta_items.push(format!("<span>{}</span>", escape_html(updated)));
        }
    }
    if !meta_items.is_empty() {
        body.push_str("<div class=\"exp-meta\">");
        body.push_str(&meta_items.join("<span class=\"sep\">·</span>"));
        body.push_str("</div>");
    }
    body.push_str("</header>");

    if opts.include_run_settings {
        if conv.system_instruction.is_some() || conv.run_settings.is_some() {
            body.push_str("<section class=\"exp-settings\">");
            if let Some(ref si) = conv.system_instruction {
                body.push_str(&format!(
                    "<details><summary>System instructions</summary><div class=\"exp-si\">{}</div></details>",
                    render_markdown_to_safe_html(si)
                ));
            }
            if let Some(ref rs) = conv.run_settings {
                let mut chips = Vec::new();
                if let Some(t) = rs.temperature {
                    chips.push(format!("Temperature: {t}"));
                }
                if let Some(ref lvl) = rs.thinking_level {
                    chips.push(format!("Thinking: {lvl}"));
                }
                if let Some(tp) = rs.top_p {
                    chips.push(format!("Top-P: {tp}"));
                }
                for tool in &rs.tools {
                    if tool.enabled {
                        chips.push(tool.label.clone());
                    }
                }
                if !chips.is_empty() {
                    body.push_str("<div class=\"exp-setting-chips\">");
                    for c in chips {
                        body.push_str(&format!("<span class=\"chip\">{}</span>", escape_html(&c)));
                    }
                    body.push_str("</div>");
                }
            }
            body.push_str("</section>");
        }
    }

    body.push_str("<main class=\"exp-stream\">");
    for turn in &conv.turns {
        let role_class = match turn.role {
            TurnRole::User => "turn-user",
            TurnRole::Model => "turn-model",
        };
        body.push_str(&format!(
            "<article class=\"exp-turn {role_class}\" id=\"turn-{}\">",
            turn.turn_index
        ));

        if opts.include_thoughts && !turn.thought_blocks.is_empty() {
            let joined = turn.thought_blocks.join("\n\n");
            let label = match opts.theme {
                ExportTheme::AntigravityDark => "Thought",
                _ => "Thoughts",
            };
            body.push_str(&format!(
                "<details class=\"exp-thoughts\"><summary>{label}</summary><div class=\"exp-thoughts-body\">{}</div></details>",
                render_markdown_to_safe_html(&joined)
            ));
        }

        body.push_str("<div class=\"exp-turn-body\">");
        for (idx, block) in turn.content_blocks.iter().enumerate() {
            match block {
                ContentBlock::MarkdownText { text } => {
                    body.push_str(&render_markdown_to_safe_html(text));
                }
                ContentBlock::CodeExecution {
                    language,
                    code,
                    output,
                    ..
                } => {
                    let lang = language.as_deref().unwrap_or("python");
                    body.push_str(&render_code_block_html(lang, code, idx));
                    if let Some(out) = output {
                        body.push_str(&format!(
                            "<pre class=\"exp-exec-out\"><code>{}</code></pre>",
                            escape_html(out)
                        ));
                    }
                }
                ContentBlock::ToolCall {
                    name,
                    args_json,
                    response_json,
                } => {
                    body.push_str(&format!(
                        "<div class=\"exp-tool-call\"><div class=\"exp-tool-name\">{}</div>",
                        escape_html(name)
                    ));
                    if let Some(a) = args_json {
                        body.push_str(&format!("<pre><code>{}</code></pre>", escape_html(a)));
                    }
                    if let Some(r) = response_json {
                        body.push_str(&format!("<pre><code>{}</code></pre>", escape_html(r)));
                    }
                    body.push_str("</div>");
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
                    let mt = mime_type.as_deref().unwrap_or("");
                    body.push_str(&format!(
                        "<div class=\"exp-attachment\"><span>{}</span> <span>{}</span></div>",
                        escape_html(display),
                        escape_html(mt)
                    ));
                }
                ContentBlock::Grounding { queries, sources } => {
                    body.push_str("<div class=\"exp-grounding\">");
                    if !queries.is_empty() {
                        body.push_str(&format!(
                            "<div class=\"exp-queries\">Search: {}</div>",
                            escape_html(&queries.join(" · "))
                        ));
                    }
                    if !sources.is_empty() {
                        body.push_str("<ul class=\"exp-sources\">");
                        for s in sources {
                            body.push_str(&format!(
                                "<li><a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">{}</a></li>",
                                escape_html(&s.uri),
                                escape_html(&s.title)
                            ));
                        }
                        body.push_str("</ul>");
                    }
                    body.push_str("</div>");
                }
            }
        }
        body.push_str("</div>");

        if opts.include_timestamps_and_tokens {
            if let Some(ref ts) = turn.timestamp {
                body.push_str(&format!(
                    "<footer class=\"exp-turn-meta\">{}</footer>",
                    escape_html(ts)
                ));
            }
        }
        body.push_str("</article>");
    }
    body.push_str("</main>");

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>{title} — AI Studio Exporter</title>
<style>
:root {{
  --bg: {bg};
  --surface: {surface};
  --user-pill: {user_pill};
  --text: {text};
  --text-strong: {text_strong};
  --muted: {muted};
  --border: {border};
  --code-bg: {code_bg};
  --accent: {accent};
}}
* {{ box-sizing: border-box; }}
body {{
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: 'Google Sans Flex', 'Google Sans Text', 'Inter', -apple-system, BlinkMacSystemFont, sans-serif;
  font-size: 14px;
  line-height: 1.65;
  -webkit-font-smoothing: antialiased;
}}
.exp-wrap {{
  max-width: 980px;
  margin: 0 auto;
  padding: 28px 24px 64px;
}}
.exp-header {{
  border-bottom: 1px solid var(--border);
  padding-bottom: 16px;
  margin-bottom: 24px;
}}
.exp-header h1 {{
  margin: 0 0 8px;
  font-size: 18px;
  font-weight: 500;
  color: var(--text-strong);
}}
.exp-meta {{
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  font-size: 12px;
  color: var(--muted);
}}
.exp-settings {{
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 10px;
  padding: 12px 14px;
  margin-bottom: 28px;
  font-size: 13px;
}}
.exp-setting-chips {{
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 8px;
}}
.chip {{
  padding: 2px 8px;
  border-radius: 6px;
  border: 1px solid var(--border);
  font-size: 12px;
  color: var(--muted);
}}
.exp-stream {{
  display: flex;
  flex-direction: column;
  gap: 28px;
}}
.turn-user {{
  display: flex;
  flex-direction: column;
  align-items: flex-end;
}}
.turn-user .exp-turn-body {{
  background: var(--user-pill);
  border-radius: 18px;
  padding: 10px 16px;
  max-width: 82%;
  color: var(--text-strong);
}}
.turn-user .exp-turn-body p:first-child {{ margin-top: 0; }}
.turn-user .exp-turn-body p:last-child {{ margin-bottom: 0; }}
.turn-model .exp-turn-body {{
  width: 100%;
}}
.turn-model strong {{ color: var(--text-strong); }}
.exp-thoughts {{
  border: 1px solid var(--border);
  background: var(--surface);
  border-radius: 10px;
  padding: 8px 12px;
  margin-bottom: 12px;
}}
.exp-thoughts summary {{
  cursor: pointer;
  color: var(--muted);
  font-size: 13px;
  font-weight: 500;
}}
.exp-thoughts-body {{
  margin-top: 10px;
  font-size: 13px;
  color: var(--muted);
}}
.exp-code-block {{
  border: 1px solid var(--border);
  border-radius: 10px;
  overflow: hidden;
  margin: 14px 0;
  background: var(--code-bg);
}}
.exp-code-header {{
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 6px 12px;
  border-bottom: 1px solid var(--border);
  font-size: 12px;
  color: var(--muted);
}}
.exp-code-copy {{
  background: transparent;
  border: 1px solid var(--border);
  color: var(--muted);
  border-radius: 6px;
  padding: 2px 8px;
  font-size: 11px;
  cursor: pointer;
}}
.exp-code-pre {{
  margin: 0;
  padding: 12px 14px;
  overflow-x: auto;
  font-family: 'Google Sans Code', 'JetBrains Mono', ui-monospace, monospace;
  font-size: 13px;
  line-height: 1.55;
}}
.exp-turn-meta {{
  margin-top: 8px;
  font-size: 11px;
  color: var(--muted);
}}
.exp-attachment, .exp-tool-call, .exp-grounding {{
  border: 1px solid var(--border);
  background: var(--surface);
  border-radius: 8px;
  padding: 8px 12px;
  margin: 8px 0;
  font-size: 12px;
  color: var(--muted);
}}
.exp-sources {{ margin: 6px 0 0; padding-left: 18px; }}
.exp-sources a {{ color: var(--accent); text-decoration: none; }}
.tok-keyword {{ color: #c586c0; }}
.tok-string {{ color: #ce9178; }}
.tok-comment {{ color: #6a9955; }}
.tok-constant {{ color: #b5cea8; }}
.tok-entity {{ color: #dcdcaa; }}
.tok-storage {{ color: #569cd6; }}
</style>
</head>
<body>
<div class="exp-wrap">
{body}
</div>
<script>
document.addEventListener('click', (e) => {{
  const btn = e.target.closest('[data-action="copy-code"]');
  if (!btn) return;
  const code = btn.closest('.exp-code-block')?.querySelector('code')?.textContent || '';
  navigator.clipboard?.writeText(code).then(() => {{
    const prev = btn.textContent;
    btn.textContent = 'Copied';
    setTimeout(() => (btn.textContent = prev), 1400);
  }});
}});
</script>
</body>
</html>"#,
        title = escape_html(&conv.title),
        bg = bg,
        surface = surface,
        user_pill = user_pill,
        text = text,
        text_strong = text_strong,
        muted = muted,
        border = border,
        code_bg = code_bg,
        accent = accent,
        body = body,
    )
}
