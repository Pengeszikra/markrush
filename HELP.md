# md-rush - minimal CLI markdown editor and viewer

## Usage

```
md-rush [file]                      edit (an empty buffer without a file)
md-rush -v file.md [more.md …]      view: the markdown rendered for the terminal
md-rush --html file.md [--full]     the smallest HTML on stdout (--full: a whole page with the code colours)
md-rush -p file                     print the file as written, coloured
md-rush -c file                     copy the file to the clipboard
```

`-` reads stdin (`-v`, `--html`).

## View options

- `-v`, `--view`, `-md`  Render markdown: headings, paragraphs wrapped to the width, nested lists, quotes, tables
  (folded when too wide), rules, code blocks in their own colours, pictures. A code file (.js, .html, .css, .json,
  .sh, .rs, .c, .go, .py, .wat) is shown as one coloured block.
- `--width N`  The width (default: the terminal's, at most 120). One character of room is kept on each side.
- `--page`  Through `less -R` when longer than the screen.
- `--plain`  No colours.
- `--no-images`, `--image-rows N`  Pictures (`![alt](file.png)`, `https://…` through curl, `data:`) are drawn in
  half blocks, at most N rows high (default 20). PNG and GIF; other formats keep their alt text.

## Code colours

The languages nest: an html code block's `<script>` is JavaScript, its `/** jsDoc */` gets its @tags, names and
`{TypeScript types}` coloured, a `<style>` is CSS, an `onclick="…"` is JavaScript. Also JSON, shell, Rust, C, Go,
Python, WAT. The same colours in the editor, `-p`, `-v` and `--html`.

## Editor basics

- Modes: Normal (`Esc`), Insert (`i`), Command (`:`), Visual (`v`).
- Movement: arrows, `g g` to top, `G` to bottom, mouse wheel to scroll.
- Editing: `i` enter insert, `A` append at the line end, `I` insert at the line start, `o` / `O` open a line,
  `Backspace`/`Enter` work as expected.
- Selection: `v` to start visual; `y` yank; `p` paste.
- Undo: `u`.
- Save: `:w`; Quit: `:q`; Save+Quit: `:wq`.
- `:view` (`:v`): the buffer rendered, in `less -R`; `q` comes back.

## Notes

- Uses ANSI escape codes; best in a true-color terminal.
- Mouse support: requires a terminal that sends SGR mouse events (1006).
