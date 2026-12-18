use crate::exporters::{
    ExportOptions, ExportStrings, ExportTheme, collect_run_setting_items, display_model_name,
    filtered_turns,
};
use crate::markdown::{escape_html, render_code_block_html, render_markdown_to_safe_html};
use crate::schema::{ContentBlock, NormalizedConversation, NormalizedTurn, TurnRole};

fn turn_preview_snippet(turn: &NormalizedTurn) -> String {
    let raw = turn.searchable_text();
    let collapsed: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut snippet: String = collapsed.chars().take(72).collect();
    if collapsed.chars().count() > 72 {
        snippet.push('…');
    }
    snippet
}

fn localize_code_copy_button(html: String, copy_label: &str) -> String {
    if copy_label == "Copy" {
        return html;
    }
    html.replace(
        "data-action=\"copy-code\">Copy</button>",
        &format!("data-action=\"copy-code\">{}</button>", escape_html(copy_label)),
    )
}

/// Generates a 100% self-contained offline HTML reader matching either Antigravity Dark,
/// AI Studio Dark, AI Studio Light, or Print Clean tokens with sticky reader toolbar,
/// live search highlighting, thoughts toggle, role filter, dark/light theme switch,
/// interactive turn rail, and clean print styles (zero external network requests).
pub fn render_html(conv: &NormalizedConversation, opts: &ExportOptions) -> String {
    let strings = ExportStrings::for_language(opts.language);
    let model_name = display_model_name(conv);
    let turns = filtered_turns(conv, opts);

    let initial_theme_mode = match opts.theme {
        ExportTheme::AntigravityDark | ExportTheme::AiStudioDark => "dark",
        ExportTheme::AiStudioLight | ExportTheme::PrintClean => "light",
    };

    let (dark_bg, dark_surface, dark_user_pill, dark_text, dark_text_strong, dark_muted, dark_border, dark_code_bg, dark_accent) =
        match opts.theme {
            ExportTheme::AntigravityDark => (
                "#050507", "#121116", "#201f24", "#d6d5da", "#eff0f2", "#8e8d94", "#2e2d32",
                "#18171c", "#8ab4f8",
            ),
            _ => (
                "#191919", "#1f1f1f", "#292a2c", "#d4d4d4", "#f0f0f0", "#8a8a8a", "#2c2c2c",
                "#141414", "#a8c7fa",
            ),
        };

    let (light_bg, light_surface, light_user_pill, light_text, light_text_strong, light_muted, light_border, light_code_bg, light_accent) =
        match opts.theme {
            ExportTheme::PrintClean => (
                "#ffffff", "#fafafa", "#f2f4f7", "#1a1a1a", "#000000", "#595959", "#d9d9d9",
                "#f5f5f5", "#1a73e8",
            ),
            _ => (
                "#ffffff", "#f8f9fa", "#eef0f3", "#1f1f1f", "#111111", "#5f6368", "#dadce0",
                "#f3f4f6", "#1a73e8",
            ),
        };

    let has_thoughts = opts.include_thoughts
        && turns.iter().any(|t| !t.thought_blocks.is_empty());

    let mut body = String::with_capacity(12288);
    body.push_str("<header class=\"exp-header\">");
    body.push_str(&format!("<h1>{}</h1>", escape_html(&conv.title)));

    let mut meta_items = Vec::new();
    if let Some(ref model) = model_name {
        meta_items.push(format!("<span>{}</span>", escape_html(model)));
    }
    if opts.include_timestamps_and_tokens {
        if let Some(tokens) = conv.total_tokens {
            meta_items.push(format!("<span>{tokens} {}</span>", escape_html(strings.tokens)));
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
        let setting_items = conv
            .run_settings
            .as_ref()
            .map(|rs| collect_run_setting_items(rs, &strings))
            .unwrap_or_default();
        if conv.system_instruction.is_some() || !setting_items.is_empty() {
            body.push_str("<section class=\"exp-settings\">");
            if let Some(ref si) = conv.system_instruction {
                body.push_str(&format!(
                    "<details><summary>{}</summary><div class=\"exp-si\">{}</div></details>",
                    escape_html(strings.system_instructions),
                    localize_code_copy_button(render_markdown_to_safe_html(si), strings.copy)
                ));
            }
            if !setting_items.is_empty() {
                body.push_str(&format!(
                    "<div class=\"exp-settings-label\">{}</div>",
                    escape_html(strings.run_settings)
                ));
                body.push_str("<div class=\"exp-setting-chips\">");
                for (label, value) in setting_items {
                    body.push_str(&format!(
                        "<span class=\"chip\"><strong>{}:</strong> {}</span>",
                        escape_html(&label),
                        escape_html(&value)
                    ));
                }
                body.push_str("</div>");
            }
            body.push_str("</section>");
        }
    }

    let mut rail_html = String::with_capacity(2048);
    rail_html.push_str(&format!(
        "<nav class=\"exp-rail\" aria-label=\"{}\">",
        escape_html(strings.turn_rail_aria)
    ));

    body.push_str("<main class=\"exp-stream\">");
    for turn in &turns {
        let (role_class, role_attr, role_label) = match turn.role {
            TurnRole::User => ("turn-user", "user", strings.user),
            TurnRole::Model => ("turn-model", "model", strings.model),
        };
        let display_num = turn.turn_index + 1;
        let preview = turn_preview_snippet(turn);
        let rail_title = if preview.is_empty() {
            format!("{role_label} #{display_num}")
        } else {
            format!("{role_label} #{display_num}: {preview}")
        };
        rail_html.push_str(&format!(
            "<a class=\"exp-rail-tick exp-rail-{role_attr}\" href=\"#turn-{}\" data-rail-target=\"turn-{}\" data-role=\"{role_attr}\" title=\"{}\" aria-label=\"{}\"></a>",
            turn.turn_index,
            turn.turn_index,
            escape_html(&rail_title),
            escape_html(&rail_title),
        ));

        body.push_str(&format!(
            "<article class=\"exp-turn {role_class}\" id=\"turn-{}\" data-role=\"{role_attr}\" data-turn=\"{display_num}\">",
            turn.turn_index
        ));
        body.push_str(&format!(
            "<div class=\"exp-turn-role\">{role_label} · #{display_num}</div>"
        ));

        if opts.include_thoughts && !turn.thought_blocks.is_empty() {
            let joined = turn.thought_blocks.join("\n\n");
            let label = match opts.theme {
                ExportTheme::AntigravityDark => strings.thought_singular,
                _ => strings.thoughts,
            };
            body.push_str(&format!(
                "<details class=\"exp-thoughts\"><summary>{}</summary><div class=\"exp-thoughts-body\">{}</div></details>",
                escape_html(label),
                localize_code_copy_button(render_markdown_to_safe_html(&joined), strings.copy)
            ));
        }

        body.push_str("<div class=\"exp-turn-body\">");
        for (idx, block) in turn.content_blocks.iter().enumerate() {
            match block {
                ContentBlock::MarkdownText { text } => {
                    body.push_str(&localize_code_copy_button(
                        render_markdown_to_safe_html(text),
                        strings.copy,
                    ));
                }
                ContentBlock::CodeExecution {
                    language,
                    code,
                    output,
                    ..
                } => {
                    let lang = language.as_deref().unwrap_or("python");
                    body.push_str(&localize_code_copy_button(
                        render_code_block_html(lang, code, idx),
                        strings.copy,
                    ));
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
                        "<div class=\"exp-tool-call\"><div class=\"exp-tool-name\">{}: {}</div>",
                        escape_html(strings.tool_label),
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
                        "<div class=\"exp-attachment\"><span>{}: {}</span> <span>{}</span></div>",
                        escape_html(strings.attachment_label),
                        escape_html(display),
                        escape_html(mt)
                    ));
                }
                ContentBlock::Grounding { queries, sources } => {
                    body.push_str("<div class=\"exp-grounding\">");
                    if !queries.is_empty() {
                        body.push_str(&format!(
                            "<div class=\"exp-queries\">{}: {}</div>",
                            escape_html(strings.search_label),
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
    rail_html.push_str("</nav>");

    let thoughts_disabled_attr = if has_thoughts { "" } else { " disabled" };
    let initial_theme_btn_label = if initial_theme_mode == "dark" {
        strings.light_theme
    } else {
        strings.dark_theme
    };

    let toolbar_html = format!(
        r#"<div class="exp-toolbar" role="region" aria-label="Reader controls">
  <div class="exp-toolbar-inner">
    <div class="exp-search-group">
      <input type="search" class="exp-search-input" placeholder="{search_placeholder}" aria-label="{search_placeholder}" />
      <span class="exp-match-count" aria-live="polite">0/0</span>
      <button type="button" class="exp-tb-btn" data-action="prev-hit" title="{prev_match}" aria-label="{prev_match}">↑</button>
      <button type="button" class="exp-tb-btn" data-action="next-hit" title="{next_match}" aria-label="{next_match}">↓</button>
    </div>
    <div class="exp-role-filter" role="group" aria-label="Role filter">
      <button type="button" class="exp-tb-btn active" data-role-filter="all">{filter_all}</button>
      <button type="button" class="exp-tb-btn" data-role-filter="user">{filter_user}</button>
      <button type="button" class="exp-tb-btn" data-role-filter="model">{filter_model}</button>
    </div>
    <div class="exp-toolbar-actions">
      <button type="button" class="exp-tb-btn" data-action="toggle-thoughts"{thoughts_disabled}>{expand_thoughts}</button>
      <button type="button" class="exp-tb-btn" data-action="toggle-theme" title="{toggle_theme}">{theme_btn}</button>
      <button type="button" class="exp-tb-btn" data-action="print">{print}</button>
    </div>
  </div>
</div>"#,
        search_placeholder = escape_html(strings.search_placeholder),
        prev_match = escape_html(strings.prev_match),
        next_match = escape_html(strings.next_match),
        filter_all = escape_html(strings.filter_all),
        filter_user = escape_html(strings.filter_user),
        filter_model = escape_html(strings.filter_model),
        thoughts_disabled = thoughts_disabled_attr,
        expand_thoughts = escape_html(strings.expand_thoughts),
        toggle_theme = escape_html(strings.toggle_theme),
        theme_btn = escape_html(initial_theme_btn_label),
        print = escape_html(strings.print),
    );

    let js_copied = serde_json::to_string(strings.copied).unwrap_or_else(|_| "\"Copied\"".into());
    let js_expand =
        serde_json::to_string(strings.expand_thoughts).unwrap_or_else(|_| "\"Expand all thoughts\"".into());
    let js_collapse =
        serde_json::to_string(strings.collapse_thoughts).unwrap_or_else(|_| "\"Collapse all thoughts\"".into());
    let js_light = serde_json::to_string(strings.light_theme).unwrap_or_else(|_| "\"Light\"".into());
    let js_dark = serde_json::to_string(strings.dark_theme).unwrap_or_else(|_| "\"Dark\"".into());

    format!(
        r#"<!doctype html>
<html lang="{lang_code}" data-theme="{initial_theme_mode}">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>{title} — AI Studio Exporter</title>
<style>
:root,
:root[data-theme="dark"] {{
  --bg: {dark_bg};
  --surface: {dark_surface};
  --user-pill: {dark_user_pill};
  --text: {dark_text};
  --text-strong: {dark_text_strong};
  --muted: {dark_muted};
  --border: {dark_border};
  --code-bg: {dark_code_bg};
  --accent: {dark_accent};
  --hit-bg: rgba(168, 199, 250, 0.25);
  --hit-active-bg: rgba(168, 199, 250, 0.55);
  --tok-keyword: #c586c0;
  --tok-string: #ce9178;
  --tok-comment: #6a9955;
  --tok-constant: #b5cea8;
  --tok-entity: #dcdcaa;
  --tok-storage: #569cd6;
}}
:root[data-theme="light"] {{
  --bg: {light_bg};
  --surface: {light_surface};
  --user-pill: {light_user_pill};
  --text: {light_text};
  --text-strong: {light_text_strong};
  --muted: {light_muted};
  --border: {light_border};
  --code-bg: {light_code_bg};
  --accent: {light_accent};
  --hit-bg: rgba(26, 115, 232, 0.18);
  --hit-active-bg: rgba(26, 115, 232, 0.42);
  --tok-keyword: #af00db;
  --tok-string: #a31515;
  --tok-comment: #008000;
  --tok-constant: #098658;
  --tok-entity: #795e26;
  --tok-storage: #0000ff;
}}
* {{ box-sizing: border-box; }}
html {{ scroll-behavior: smooth; }}
body {{
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: 'Google Sans Flex', 'Google Sans Text', 'Inter', -apple-system, BlinkMacSystemFont, sans-serif;
  font-size: 14px;
  line-height: 1.65;
  -webkit-font-smoothing: antialiased;
}}
.exp-toolbar {{
  position: sticky;
  top: 0;
  z-index: 40;
  background: var(--surface);
  border-bottom: 1px solid var(--border);
}}
.exp-toolbar-inner {{
  max-width: 1020px;
  margin: 0 auto;
  padding: 8px 16px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  justify-content: space-between;
}}
.exp-search-group {{
  display: flex;
  align-items: center;
  gap: 6px;
  flex: 1 1 220px;
  max-width: 360px;
}}
.exp-search-input {{
  flex: 1;
  min-width: 120px;
  padding: 5px 10px;
  border-radius: 8px;
  border: 1px solid var(--border);
  background: var(--bg);
  color: var(--text-strong);
  font-size: 12.5px;
}}
.exp-match-count {{
  font-size: 11.5px;
  color: var(--muted);
  min-width: 36px;
  text-align: center;
  font-variant-numeric: tabular-nums;
}}
.exp-role-filter,
.exp-toolbar-actions {{
  display: flex;
  align-items: center;
  gap: 4px;
  flex-wrap: wrap;
}}
.exp-tb-btn {{
  padding: 5px 9px;
  border-radius: 7px;
  border: 1px solid var(--border);
  background: var(--bg);
  color: var(--text);
  font-size: 12px;
  cursor: pointer;
  line-height: 1.2;
}}
.exp-tb-btn:hover:not(:disabled) {{
  border-color: var(--accent);
  color: var(--text-strong);
}}
.exp-tb-btn.active {{
  background: var(--user-pill);
  border-color: var(--accent);
  color: var(--text-strong);
  font-weight: 500;
}}
.exp-tb-btn:disabled {{
  opacity: 0.45;
  cursor: not-allowed;
}}
.exp-layout {{
  position: relative;
  max-width: 1020px;
  margin: 0 auto;
  padding: 24px 44px 64px 24px;
}}
.exp-wrap {{
  max-width: 920px;
  margin: 0 auto;
}}
.exp-header {{
  border-bottom: 1px solid var(--border);
  padding-bottom: 16px;
  margin-bottom: 24px;
}}
.exp-header h1 {{
  margin: 0 0 8px;
  font-size: 19px;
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
.exp-settings summary {{
  cursor: pointer;
  font-weight: 500;
  color: var(--text-strong);
}}
.exp-settings-label {{
  margin-top: 10px;
  font-size: 11.5px;
  font-weight: 500;
  color: var(--muted);
}}
.exp-setting-chips {{
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 6px;
}}
.chip {{
  padding: 2px 8px;
  border-radius: 6px;
  border: 1px solid var(--border);
  font-size: 12px;
  color: var(--muted);
}}
.chip strong {{
  color: var(--text);
  font-weight: 500;
}}
.exp-stream {{
  display: flex;
  flex-direction: column;
  gap: 28px;
}}
.exp-turn {{
  scroll-margin-top: 64px;
}}
.exp-turn.exp-hidden {{
  display: none;
}}
.exp-turn-role {{
  font-size: 11px;
  color: var(--muted);
  margin-bottom: 6px;
  letter-spacing: 0.02em;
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
.exp-rail {{
  position: fixed;
  right: 12px;
  top: 72px;
  bottom: 24px;
  width: 22px;
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  justify-content: center;
  gap: 5px;
  overflow-y: auto;
  z-index: 30;
}}
.exp-rail-tick {{
  display: block;
  height: 3px;
  border-radius: 999px;
  background: var(--border);
  transition: width 120ms ease, background 120ms ease;
}}
.exp-rail-user {{ width: 14px; }}
.exp-rail-model {{ width: 10px; }}
.exp-rail-tick:hover,
.exp-rail-tick.active {{
  width: 20px;
  background: var(--accent);
}}
.exp-rail-tick.exp-hidden {{ display: none; }}
mark.exp-hit {{
  background: var(--hit-bg);
  color: inherit;
  border-radius: 3px;
  padding: 0 1px;
}}
mark.exp-hit-active {{
  background: var(--hit-active-bg);
  outline: 1px solid var(--accent);
}}
.tok-keyword {{ color: var(--tok-keyword); }}
.tok-string {{ color: var(--tok-string); }}
.tok-comment {{ color: var(--tok-comment); }}
.tok-constant {{ color: var(--tok-constant); }}
.tok-entity {{ color: var(--tok-entity); }}
.tok-storage {{ color: var(--tok-storage); }}

@media (max-width: 960px) {{
  .exp-rail {{ display: none; }}
  .exp-layout {{ padding: 20px 16px 56px; }}
}}

@media print {{
  :root,
  :root[data-theme="dark"],
  :root[data-theme="light"] {{
    --bg: #ffffff;
    --surface: #fafafa;
    --user-pill: #f2f4f7;
    --text: #1a1a1a;
    --text-strong: #000000;
    --muted: #525252;
    --border: #d0d0d0;
    --code-bg: #f6f6f6;
    --accent: #1a73e8;
  }}
  body {{
    background: #ffffff !important;
    color: #1a1a1a !important;
  }}
  .exp-toolbar,
  .exp-rail,
  .exp-code-copy {{
    display: none !important;
  }}
  .exp-layout {{
    max-width: none;
    padding: 0;
  }}
  .exp-header,
  .exp-turn-role,
  .exp-code-header {{
    break-inside: avoid;
    page-break-inside: avoid;
  }}
  .exp-code-pre {{
    white-space: pre-wrap;
    word-break: break-word;
  }}
}}
</style>
</head>
<body>
{toolbar_html}
<div class="exp-layout">
  <div class="exp-wrap">
    {body}
  </div>
  {rail_html}
</div>
<script>
(function () {{
  const STR = {{
    copied: {js_copied},
    expand: {js_expand},
    collapse: {js_collapse},
    light: {js_light},
    dark: {js_dark}
  }};

  // 1. Copy code buttons
  document.addEventListener('click', (e) => {{
    const btn = e.target.closest('[data-action="copy-code"]');
    if (!btn) return;
    const code = btn.closest('.exp-code-block')?.querySelector('code')?.textContent || '';
    navigator.clipboard?.writeText(code).then(() => {{
      const prev = btn.textContent;
      btn.textContent = STR.copied;
      setTimeout(() => (btn.textContent = prev), 1400);
    }});
  }});

  // 2. Theme toggle
  const themeBtn = document.querySelector('[data-action="toggle-theme"]');
  const root = document.documentElement;
  if (themeBtn) {{
    themeBtn.addEventListener('click', () => {{
      const next = root.getAttribute('data-theme') === 'dark' ? 'light' : 'dark';
      root.setAttribute('data-theme', next);
      themeBtn.textContent = next === 'dark' ? STR.light : STR.dark;
    }});
  }}

  // 3. Print
  const printBtn = document.querySelector('[data-action="print"]');
  if (printBtn) {{
    printBtn.addEventListener('click', () => window.print());
  }}

  // 4. Expand / collapse all thoughts
  const thoughtsBtn = document.querySelector('[data-action="toggle-thoughts"]');
  let thoughtsExpanded = false;
  if (thoughtsBtn && !thoughtsBtn.disabled) {{
    thoughtsBtn.addEventListener('click', () => {{
      thoughtsExpanded = !thoughtsExpanded;
      document.querySelectorAll('details.exp-thoughts').forEach((el) => {{
        el.open = thoughtsExpanded;
      }});
      thoughtsBtn.textContent = thoughtsExpanded ? STR.collapse : STR.expand;
    }});
  }}

  // 5. Role filter
  const roleButtons = Array.from(document.querySelectorAll('[data-role-filter]'));
  const turns = Array.from(document.querySelectorAll('.exp-turn'));
  const ticks = Array.from(document.querySelectorAll('.exp-rail-tick'));
  roleButtons.forEach((btn) => {{
    btn.addEventListener('click', () => {{
      const role = btn.getAttribute('data-role-filter') || 'all';
      roleButtons.forEach((b) => b.classList.toggle('active', b === btn));
      turns.forEach((t) => {{
        const match = role === 'all' || t.getAttribute('data-role') === role;
        t.classList.toggle('exp-hidden', !match);
      }});
      ticks.forEach((tk) => {{
        const match = role === 'all' || tk.getAttribute('data-role') === role;
        tk.classList.toggle('exp-hidden', !match);
      }});
      applySearch(searchInput ? searchInput.value : '');
    }});
  }});

  // 6. Live search + highlighting
  const searchInput = document.querySelector('.exp-search-input');
  const matchCountEl = document.querySelector('.exp-match-count');
  const prevBtn = document.querySelector('[data-action="prev-hit"]');
  const nextBtn = document.querySelector('[data-action="next-hit"]');
  const streamEl = document.querySelector('.exp-stream');
  let hits = [];
  let activeIdx = -1;

  function clearHighlights() {{
    if (!streamEl) return;
    streamEl.querySelectorAll('mark.exp-hit').forEach((mark) => {{
      const parent = mark.parentNode;
      if (!parent) return;
      parent.replaceChild(document.createTextNode(mark.textContent || ''), mark);
      parent.normalize();
    }});
    hits = [];
    activeIdx = -1;
  }}

  function updateCounter() {{
    if (!matchCountEl) return;
    matchCountEl.textContent = hits.length > 0 ? `${{activeIdx + 1}}/${{hits.length}}` : '0/0';
  }}

  function focusHit(index) {{
    if (hits.length === 0) {{
      updateCounter();
      return;
    }}
    hits.forEach((m) => m.classList.remove('exp-hit-active'));
    activeIdx = ((index % hits.length) + hits.length) % hits.length;
    const target = hits[activeIdx];
    const parentDetails = target.closest('details');
    if (parentDetails) parentDetails.open = true;
    target.classList.add('exp-hit-active');
    target.scrollIntoView({{ behavior: 'smooth', block: 'center' }});
    updateCounter();
  }}

  function applySearch(rawQuery) {{
    clearHighlights();
    const q = (rawQuery || '').trim();
    if (!q || !streamEl) {{
      updateCounter();
      return;
    }}
    const lowerQ = q.toLowerCase();
    const walker = document.createTreeWalker(streamEl, NodeFilter.SHOW_TEXT, {{
      acceptNode(node) {{
        const parent = node.parentElement;
        if (!parent) return NodeFilter.FILTER_REJECT;
        if (parent.closest('.exp-hidden, script, style, button, mark.exp-hit')) {{
          return NodeFilter.FILTER_REJECT;
        }}
        return node.nodeValue && node.nodeValue.toLowerCase().includes(lowerQ)
          ? NodeFilter.FILTER_ACCEPT
          : NodeFilter.FILTER_SKIP;
      }}
    }});
    const textNodes = [];
    let current;
    while ((current = walker.nextNode())) textNodes.push(current);

    for (const node of textNodes) {{
      const text = node.nodeValue || '';
      const lower = text.toLowerCase();
      let pos = 0;
      let idx = lower.indexOf(lowerQ, pos);
      if (idx === -1) continue;
      const frag = document.createDocumentFragment();
      while (idx !== -1) {{
        if (idx > pos) {{
          frag.appendChild(document.createTextNode(text.slice(pos, idx)));
        }}
        const mark = document.createElement('mark');
        mark.className = 'exp-hit';
        mark.textContent = text.slice(idx, idx + q.length);
        frag.appendChild(mark);
        hits.push(mark);
        pos = idx + q.length;
        idx = lower.indexOf(lowerQ, pos);
      }}
      if (pos < text.length) {{
        frag.appendChild(document.createTextNode(text.slice(pos)));
      }}
      node.parentNode?.replaceChild(frag, node);
    }}

    if (hits.length > 0) {{
      focusHit(0);
    }} else {{
      updateCounter();
    }}
  }}

  if (searchInput) {{
    searchInput.addEventListener('input', () => applySearch(searchInput.value));
    searchInput.addEventListener('keydown', (e) => {{
      if (e.key === 'Enter' && hits.length > 0) {{
        e.preventDefault();
        focusHit(activeIdx + (e.shiftKey ? -1 : 1));
      }} else if (e.key === 'Escape') {{
        searchInput.value = '';
        applySearch('');
      }}
    }});
  }}
  if (prevBtn) prevBtn.addEventListener('click', () => focusHit(activeIdx - 1));
  if (nextBtn) nextBtn.addEventListener('click', () => focusHit(activeIdx + 1));

  // 7. Turn rail active scroll tracking
  if ('IntersectionObserver' in window && turns.length > 0 && ticks.length > 0) {{
    const tickMap = new Map(ticks.map((t) => [t.getAttribute('data-rail-target'), t]));
    const io = new IntersectionObserver(
      (entries) => {{
        const visible = entries
          .filter((en) => en.isIntersecting)
          .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
        if (visible.length === 0) return;
        const id = visible[0].target.id;
        ticks.forEach((tk) => tk.classList.remove('active'));
        const activeTick = tickMap.get(id);
        if (activeTick) activeTick.classList.add('active');
      }},
      {{ rootMargin: '-80px 0px -65% 0px', threshold: 0.01 }}
    );
    turns.forEach((t) => io.observe(t));
  }}
}})();
</script>
</body>
</html>"#,
        lang_code = strings.lang_code,
        initial_theme_mode = initial_theme_mode,
        title = escape_html(&conv.title),
        dark_bg = dark_bg,
        dark_surface = dark_surface,
        dark_user_pill = dark_user_pill,
        dark_text = dark_text,
        dark_text_strong = dark_text_strong,
        dark_muted = dark_muted,
        dark_border = dark_border,
        dark_code_bg = dark_code_bg,
        dark_accent = dark_accent,
        light_bg = light_bg,
        light_surface = light_surface,
        light_user_pill = light_user_pill,
        light_text = light_text,
        light_text_strong = light_text_strong,
        light_muted = light_muted,
        light_border = light_border,
        light_code_bg = light_code_bg,
        light_accent = light_accent,
        toolbar_html = toolbar_html,
        body = body,
        rail_html = rail_html,
        js_copied = js_copied,
        js_expand = js_expand,
        js_collapse = js_collapse,
        js_light = js_light,
        js_dark = js_dark,
    )
}
