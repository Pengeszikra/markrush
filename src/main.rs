// src/main.rs: the command line and the editor loop. The editor lives in app/, the markdown reader and the colours
// in md/ (a port of spider-paint's src/md: nested code colours, markdown rendered for the terminal and as HTML).

#[path = "struct.rs"]
mod r#struct;

mod app;
mod md;
mod ui;

use std::io::{self, IsTerminal, Read, Write};
use std::process;

use app::arguments::{parse_args, CliConfig};
use app::editor::Editor;
use app::helpers::{copy_file_and_preview, print_highlighted, read_terminal_size};
use app::keyboard::read_key;
use r#struct::{Key, RawModeGuard};

const HELP: &str = include_str!("../HELP.md");

fn read_input(path: &str) -> io::Result<String> {
    if path == "-" {
        let mut s = String::new();
        io::stdin().read_to_string(&mut s)?;
        Ok(s)
    } else {
        std::fs::read_to_string(path)
    }
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut esc = false;
    for c in s.chars() {
        if esc {
            if c.is_ascii_alphabetic() {
                esc = false;
            }
            continue;
        }
        if c == '\x1b' {
            esc = true;
            continue;
        }
        out.push(c);
    }
    out
}

/// Through `less -R` when it is longer than the screen (and the output is a terminal); false: print it yourself.
pub fn page(text: &str) -> bool {
    let rows = read_terminal_size().map(|(r, _)| r).unwrap_or(0);
    if !io::stdout().is_terminal() || text.lines().count() < rows {
        return false;
    }
    let Ok(mut child) = process::Command::new("less").arg("-R").stdin(process::Stdio::piped()).spawn() else { return false };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
        let _ = stdin.write_all(b"\n");
    }
    child.wait().is_ok()
}

/// -v: markdown (or a code file, as one coloured block) rendered for the terminal
fn view(cfg: &CliConfig) -> io::Result<()> {
    let cols = read_terminal_size().map(|(_, c)| c).unwrap_or(100);
    let width = cfg.width.unwrap_or(cols.min(120)).max(20);
    let rows = cfg.image_rows.unwrap_or(20).min(read_terminal_size().map(|(r, _)| r.saturating_sub(4)).unwrap_or(40)).max(6);
    let mut parts = vec![];
    for f in &cfg.files {
        let text = read_input(f)?;
        let name = if f == "-" { "stdin" } else { f.rsplit('/').next().unwrap_or(f) };
        let head = if cfg.files.len() > 1 { format!("\x1b[2m── {name} ──\x1b[0m\n") } else { String::new() };
        parts.push(head + &md::view(&text, f, width, cfg.images && !cfg.plain, rows));
    }
    let mut out = parts.join("\n\n");
    if cfg.plain {
        out = strip_ansi(&out);
    }
    if cfg.page && page(&out) {
        return Ok(());
    }
    println!("{out}");
    Ok(())
}

fn main() {
    let config = parse_args(std::env::args().skip(1));

    if config.help {
        // the help is markdown: rendered on a terminal, as written into a pipe
        let cols = read_terminal_size().map(|(_, c)| c).unwrap_or(100);
        if io::stdout().is_terminal() {
            println!("{}", md::view(HELP, "HELP.md", cols.min(100), false, 0));
        } else {
            print!("{HELP}");
        }
        return;
    }
    let need_file = config.copy_mode || config.print_mode || config.view_mode || config.html_mode;
    if need_file && config.files.is_empty() {
        eprintln!("No file given (- reads stdin). md-rush --help");
        process::exit(2);
    }
    let res = if config.view_mode {
        view(&config)
    } else if config.html_mode {
        config.files.iter().try_for_each(|f| read_input(f).map(|t| print!("{}", md::html(&t, f, config.html_page))))
    } else if config.copy_mode {
        copy_file_and_preview(config.file().unwrap())
    } else if config.print_mode {
        config.files.iter().try_for_each(|f| print_highlighted(f))
    } else {
        edit(config.file());
        Ok(())
    };
    if let Err(e) = res {
        eprintln!("{}: {e}", config.file().unwrap_or(""));
        process::exit(1);
    }
}

fn edit(file: Option<&str>) {
    let _raw = match RawModeGuard::new() {
        Ok(g) => g,
        Err(e) => {
            eprintln!("Failed to enter raw mode: {e}");
            process::exit(1);
        }
    };
    let screen_rows = read_terminal_size().map(|(r, _)| r).unwrap_or(24);
    let mut editor = Editor::open(file, screen_rows);
    let stdin = io::stdin();
    let mut stdin = stdin.lock();
    let mut needs_render = true;
    loop {
        if needs_render {
            editor.ensure_cursor_visible();
            editor.render();
        }
        let key = read_key(&mut stdin);
        needs_render = !matches!(key, Key::Unknown);
        if editor.handle_key(key) {
            break;
        }
    }
    editor.finish();
}
