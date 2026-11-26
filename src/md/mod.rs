// The markdown reader and the code colours, shared by the editor (source colours), -v (markdown rendered for the
// terminal) and --html (the smallest HTML). No dependencies; a port of spider-paint's src/md.
pub mod highlight;
pub mod image;
pub mod markdown;

use std::ops::Range;
use std::path::Path;

/// A coloured byte range of a text (for the editor's renderer).
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub range: Range<usize>,
    pub style: &'static str,
}

/// The tokens of `text` (in `lang`) as byte ranges; plain text gets no span.
pub fn spans(text: &str, lang: &str) -> Vec<Span> {
    let mut out = vec![];
    let mut pos = 0;
    for (t, s) in highlight::highlight(text, lang) {
        let end = pos + t.len();
        if !s.is_empty() {
            out.push(Span { range: pos..end, style: s });
        }
        pos = end;
    }
    out
}

/// A markdown file (or any code file: one coloured block) as terminal text, `width` wide with one character of room
/// on each side; its pictures drawn `rows` high when `images` (read next to `file`).
pub fn view(text: &str, file: &str, width: usize, images: bool, rows: usize) -> String {
    let lang = highlight::lang_of_path(file);
    let md = if lang != "md" {
        let longest = text.split(|c| c != '`').map(|r| r.len()).max().unwrap_or(0);
        let fence = "`".repeat(3.max(longest + 1));
        format!("{fence}{lang}\n{}\n{fence}", text.strip_suffix('\n').unwrap_or(text))
    } else {
        text.to_string()
    };
    let dir = Path::new(file).parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let pic = |src: &str, _alt: &str, cols: usize| -> Option<Vec<String>> {
        let img = image::decode(&image::load(src, &dir)?)?;
        Some(image::image_lines(&img, cols, rows))
    };
    let blocks = markdown::parse(&md);
    let (lines, _) = markdown::to_ansi(&blocks, width.saturating_sub(2).max(10), if images && lang == "md" { Some(&pic) } else { None });
    lines.iter().map(|l| if l.is_empty() { String::new() } else { format!(" {l}") }).collect::<Vec<_>>().join("\n")
}

/// A markdown file as HTML: the fragment, or (`page`) a whole page with the code colours' stylesheet.
pub fn html(text: &str, file: &str, page: bool) -> String {
    let lang = highlight::lang_of_path(file);
    let body = if lang != "md" {
        format!("<pre data-lang=\"{lang}\"><code>{}</code></pre>", markdown::code_html(text, lang))
    } else {
        markdown::to_html(&markdown::parse(text), &|h| h.to_string())
    };
    if !page {
        return body;
    }
    let title = markdown::outline(&markdown::parse(text)).first().map(|h| markdown::esc(&h.1)).unwrap_or_else(|| markdown::esc(file));
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{title}</title><style>\nbody{{margin:0 auto;max-width:860px;padding:24px;font:16px/1.6 system-ui,sans-serif;background:#111314;color:#c9cdc2}}\na{{color:#7fb7ff}}code{{font:14px monospace;color:#9fd4ff}}pre{{background:#181a1c;padding:14px;overflow:auto}}pre code{{color:#c9cdc2}}\ntable{{border-collapse:collapse}}td,th{{border:1px solid #333;padding:4px 8px}}blockquote{{border-left:3px solid #5a6a5a;margin-left:0;padding-left:14px}}img{{max-width:100%}}\n{}\n</style></head><body class=\"md\">\n{body}\n</body></html>\n",
        markdown::code_css(".md")
    )
}
