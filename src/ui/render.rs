use std::io::{self, Write};
use std::ops::Range;

use crate::md::{highlight::color_of, Span};

// the editor colours the text as written, with the same palette as the rendered view (24-bit)
const SEL_BG: &str = "\u{1b}[48;5;238m"; // dark grey selection background
const RESET: &str = "\u{1b}[0m";

pub fn style_color(style: &str) -> Option<String> {
    let hex = color_of(style)?.trim_start_matches('#');
    let v: Vec<u8> = (0..3).map(|k| u8::from_str_radix(&hex[k * 2..k * 2 + 2], 16).unwrap_or(0)).collect();
    Some(format!("\u{1b}[{}38;2;{};{};{}m", if style == "hd" || style == "bd" { "1;" } else if style == "it" { "3;" } else { "" }, v[0], v[1], v[2]))
}

fn render_segment_into(
    out: &mut String,
    full_text: &str,
    range: Range<usize>,
    style: &str,
    selection_abs: Option<(usize, usize)>,
) {
    let start = range.start;
    let mut end = range.end;
    if start >= end || start >= full_text.len() {
        return;
    }
    end = end.min(full_text.len());

    let base_color = style_color(style);
    let base_color = base_color.as_deref();

    let write_plain = |out: &mut String, s: usize, e: usize| {
        if s >= e {
            return;
        }
        if let Some(color) = base_color {
            out.push_str(color);
        }
        out.push_str(&full_text[s..e]);
        out.push_str(RESET);
    };

    if let Some((sel_start, sel_end)) = selection_abs {
        if sel_end > start && sel_start < end {
            let sel_s = sel_start.max(start);
            let sel_e = sel_end.min(end);

            if start < sel_s {
                write_plain(out, start, sel_s);
            }

            out.push_str(SEL_BG);
            if let Some(color) = base_color {
                out.push_str(color);
            }
            out.push_str(&full_text[sel_s..sel_e]);
            out.push_str(RESET);

            if sel_e < end {
                write_plain(out, sel_e, end);
            }
            return;
        }
    }

    write_plain(out, start, end);
}

pub fn render_content_lines<W: Write>(
    full_text: &str,
    buffer: &[String],
    line_starts: &[usize],
    scroll: usize,
    content_rows: usize,
    spans: &[Span],
    selection_abs: Option<(usize, usize)>,
    mut out: W,
) -> io::Result<()> {
    let merged_spans = merge_adjacent_spans(spans);
    let spans = merged_spans.as_slice();
    let mut span_idx = 0usize;
    let mut line_out = String::new();

    for row in 0..content_rows {
        let line_idx = scroll + row;
        if line_idx >= buffer.len() {
            out.write_all(b"\r\n")?;
            continue;
        }

        let line_start = line_starts[line_idx];
        let line_end = line_start + buffer[line_idx].len();

        while span_idx < spans.len() && spans[span_idx].range.end <= line_start {
            span_idx += 1;
        }

        line_out.clear();
        let mut pos = line_start;
        let mut local_idx = span_idx;

        while local_idx < spans.len() {
            let sp = &spans[local_idx];
            if sp.range.start >= line_end {
                break;
            }

            let seg_start = sp.range.start.max(line_start);
            let seg_end = sp.range.end.min(line_end);

            if pos < seg_start {
                render_segment_into(&mut line_out, full_text, pos..seg_start, "", selection_abs);
            }

            render_segment_into(
                &mut line_out,
                full_text,
                seg_start..seg_end,
                sp.style,
                selection_abs,
            );

            pos = seg_end;

            if sp.range.end > line_end {
                break;
            }
            local_idx += 1;
        }

        if pos < line_end {
            render_segment_into(&mut line_out, full_text, pos..line_end, "", selection_abs);
        }

        line_out.push_str(RESET);
        line_out.push_str("\r\n");
        out.write_all(line_out.as_bytes())?;

        span_idx = local_idx;
    }

    Ok(())
}

fn merge_adjacent_spans(spans: &[Span]) -> Vec<Span> {
    if spans.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<Span> = Vec::with_capacity(spans.len());
    for sp in spans {
        if let Some(last) = out.last_mut() {
            if last.style == sp.style && last.range.end == sp.range.start {
                last.range.end = sp.range.end;
                continue;
            }
        }
        out.push(sp.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_large_buffer_is_fast_path() {
        let line_count = 10_000;
        let mut buffer = Vec::with_capacity(line_count);
        for i in 0..line_count {
            buffer.push(format!("line {i} content"));
        }
        let full_text = buffer.join("\n");
        let mut starts = Vec::with_capacity(buffer.len());
        let mut offset = 0usize;
        for (i, line) in buffer.iter().enumerate() {
            starts.push(offset);
            offset += line.len();
            if i + 1 < buffer.len() {
                offset += 1;
            }
        }

        let mut out = Vec::new();
        render_content_lines(
            &full_text,
            &buffer,
            &starts,
            0,
            buffer.len(),
            &[],
            None,
            &mut out,
        )
        .expect("render should succeed");

        assert!(!out.is_empty());
    }
}
