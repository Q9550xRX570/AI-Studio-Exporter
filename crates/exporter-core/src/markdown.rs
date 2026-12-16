use ammonia::Builder as AmmoniaBuilder;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use syntect::highlighting::ThemeSet;
use syntect::html::{ClassStyle, ClassedHTMLGenerator};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

static SYNTAX_SET: OnceLock<SyntaxSet> = OnceLock::new();
static THEME_SET: OnceLock<ThemeSet> = OnceLock::new();

pub fn syntax_set() -> &'static SyntaxSet {
    SYNTAX_SET.get_or_init(SyntaxSet::load_defaults_newlines)
}

pub fn theme_set() -> &'static ThemeSet {
    THEME_SET.get_or_init(ThemeSet::load_defaults)
}

/// Renders Markdown to sanitized HTML on the Rust side, wrapping fenced code blocks with
/// language headers, copy-button hooks, and syntect CSS class tokens so WebView stays 60/120 FPS.
pub fn render_markdown_to_safe_html(markdown: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    opts.insert(Options::ENABLE_FOOTNOTES);

    let parser = Parser::new_ext(markdown, opts);
    let mut html_out = String::with_capacity(markdown.len() + 256);
    let mut in_code_block = false;
    let mut code_lang = String::new();
    let mut code_buf = String::new();
    let mut code_block_idx = 0usize;

    let mut buffer_events: Vec<Event<'_>> = Vec::new();

    for event in parser {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                flush_events(&mut buffer_events, &mut html_out);
                in_code_block = true;
                code_buf.clear();
                code_lang = match kind {
                    CodeBlockKind::Fenced(lang) => lang
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = false;
                html_out.push_str(&render_code_block_html(
                    &code_lang,
                    &code_buf,
                    code_block_idx,
                ));
                code_block_idx += 1;
            }
            Event::Text(t) if in_code_block => {
                code_buf.push_str(&t);
            }
            other => {
                buffer_events.push(other);
            }
        }
    }
    flush_events(&mut buffer_events, &mut html_out);

    sanitize_rendered_html(&html_out)
}

fn flush_events<'a>(events: &mut Vec<Event<'a>>, out: &mut String) {
    if events.is_empty() {
        return;
    }
    let drained = std::mem::take(events);
    pulldown_cmark::html::push_html(out, drained.into_iter());
}

pub fn render_code_block_html(lang: &str, code: &str, idx: usize) -> String {
    let display_lang = if lang.is_empty() { "text" } else { lang };
    let highlighted = highlight_code_classed(lang, code);
    let escaped_lang = escape_html(display_lang);
    format!(
        r#"<div class="exp-code-block" data-code-index="{idx}"><div class="exp-code-header"><span class="exp-code-lang">{escaped_lang}</span><button type="button" class="exp-code-copy" data-action="copy-code" aria-label="Copy code">Copy</button></div><pre class="exp-code-pre"><code class="exp-code-body">{highlighted}</code></pre></div>"#
    )
}

pub fn highlight_code_classed(lang: &str, code: &str) -> String {
    let ss = syntax_set();
    let syntax = ss
        .find_syntax_by_token(lang)
        .or_else(|| ss.find_syntax_by_extension(lang))
        .unwrap_or_else(|| ss.find_syntax_plain_text());

    let mut html_gen =
        ClassedHTMLGenerator::new_with_class_style(syntax, ss, ClassStyle::SpacedPrefixed { prefix: "tok-" });
    for line in LinesWithEndings::from(code) {
        let _ = html_gen.parse_html_for_line_which_includes_newline(line);
    }
    html_gen.finalize()
}

pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn sanitize_rendered_html(html: &str) -> String {
    let mut tags = HashSet::from([
        "p", "br", "hr", "h1", "h2", "h3", "h4", "h5", "h6", "strong", "em", "del", "s",
        "blockquote", "ul", "ol", "li", "a", "code", "pre", "table", "thead", "tbody", "tr",
        "th", "td", "div", "span", "button", "input", "sup", "sub",
    ]);
    let mut attrs: HashMap<&str, HashSet<&str>> = HashMap::new();
    attrs.insert("a", HashSet::from(["href", "title"]));
    attrs.insert("div", HashSet::from(["class", "data-code-index"]));
    attrs.insert("span", HashSet::from(["class"]));
    attrs.insert("pre", HashSet::from(["class"]));
    attrs.insert("code", HashSet::from(["class"]));
    attrs.insert(
        "button",
        HashSet::from(["type", "class", "data-action", "aria-label"]),
    );
    attrs.insert("input", HashSet::from(["type", "checked", "disabled"]));
    attrs.insert("th", HashSet::from(["align"]));
    attrs.insert("td", HashSet::from(["align"]));

    // Strip any unsafe attributes while keeping our exact code/token classes.
    let _ = &mut tags;
    AmmoniaBuilder::new()
        .tags(tags)
        .tag_attributes(attrs)
        .link_rel(Some("noopener noreferrer"))
        .clean(html)
        .to_string()
}
