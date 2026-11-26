#[cfg(test)]
mod tests {
    use crate::app::editor::Editor;
    use crate::app::helpers::copy_file_and_preview;
    use crate::md::{spans, Span};

    #[test]
    fn append_to_line_end_enters_insert_and_moves_cursor() {
        let mut ed = Editor::open(None, 24);
        ed.buffer = vec!["hello".to_string()];
        ed.col = 2;
        ed.command_append_line_end();
        assert_eq!(ed.col, 5);
        assert!(matches!(ed.mode, crate::r#struct::Mode::Insert));
        assert_eq!(ed.row, 0);
    }

    #[test]
    fn open_line_below_inserts_empty_line_and_positions_cursor() {
        let mut ed = Editor::open(None, 24);
        ed.buffer = vec!["aaa".into(), "bbb".into()];
        ed.row = 0;
        ed.open_line_below();

        assert_eq!(ed.buffer, vec!["aaa".to_string(), "".to_string(), "bbb".to_string()]);
        assert_eq!(ed.row, 1);
        assert_eq!(ed.col, 0);
        assert!(ed.dirty);
        assert!(matches!(ed.mode, crate::r#struct::Mode::Insert));
        assert_eq!(ed.undo.len(), 1);
    }

    #[test]
    fn clamp_cursor_limits_column_to_line_length() {
        let mut ed = Editor::open(None, 24);
        ed.buffer = vec!["hi".into()];
        ed.col = 10;
        ed.clamp_cursor();
        assert_eq!(ed.col, 2);
    }

    #[test]
    fn copy_file_and_preview_errors_on_missing_file() {
        let res = copy_file_and_preview("definitely_missing_file_12345.md");
        assert!(res.is_err());
    }

    #[test]
    fn html_comment_in_fence_is_comment() {
        let src = "```html\n<!-- x -->\n```";
        let spans = highlight(src);
        assert!(spans.iter().any(|s| s.style == "cm" && &src[s.range.clone()] == "<!-- x -->"));
    }

    #[test]
    fn rust_macro_is_a_call() {
        let src = "```rust\nprint!()\nfn main() {}\n```";
        let spans = highlight(src);
        assert!(spans.iter().any(|s| s.style == "fn" && &src[s.range.clone()] == "print!"));
        assert!(spans.iter().any(|s| s.style == "rw" && &src[s.range.clone()] == "fn"));
    }

    #[test]
    fn jsdoc_inside_a_js_fence() {
        let src = "```js\n/** @type {number} */\n```";
        let spans = highlight(src);
        assert!(spans.iter().any(|s| s.style == "jd" && &src[s.range.clone()] == "@type"));
        assert!(spans.iter().any(|s| s.style == "ty" && &src[s.range.clone()] == "number"));
        assert!(spans.iter().any(|s| s.style == "cm"));
    }

    #[test]
    fn spans_are_byte_ranges() {
        let src = "# Árvíztűrő\n\n`kód` és **fél**";
        for s in highlight(src) {
            assert!(src.is_char_boundary(s.range.start) && src.is_char_boundary(s.range.end));
        }
    }

    fn highlight(src: &str) -> Vec<Span> {
        spans(src, "md")
    }
}
