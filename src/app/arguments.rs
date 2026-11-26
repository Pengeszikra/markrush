#[derive(Clone, Default)]
pub struct CliConfig {
    pub files: Vec<String>,
    pub print_mode: bool,
    pub view_mode: bool,
    pub html_mode: bool,
    pub html_page: bool,
    pub help: bool,
    pub copy_mode: bool,
    pub plain: bool,
    pub page: bool,
    pub images: bool,
    pub width: Option<usize>,
    pub image_rows: Option<usize>,
}

impl CliConfig {
    pub fn file(&self) -> Option<&str> {
        self.files.first().map(|s| s.as_str())
    }
}

pub fn parse_args<I: Iterator<Item = String>>(args: I) -> CliConfig {
    let mut cfg = CliConfig { images: true, ..Default::default() };
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        let mut num = || args.next().and_then(|v| v.parse::<usize>().ok());
        match arg.as_str() {
            "-p" | "--print" => cfg.print_mode = true,
            "-v" | "--view" | "-md" => cfg.view_mode = true,
            "--html" => cfg.html_mode = true,
            "--full" => cfg.html_page = true,
            "--page" => cfg.page = true,
            "--plain" => cfg.plain = true,
            "--no-images" => cfg.images = false,
            "--width" | "-w" => cfg.width = num(),
            "--image-rows" => cfg.image_rows = num(),
            "-h" | "--help" | "-?" => cfg.help = true,
            "-c" | "--copy" => cfg.copy_mode = true,
            "-" => cfg.files.push(arg),
            _ if arg.starts_with('-') => eprintln!("Unknown flag: {arg}"),
            _ => cfg.files.push(arg),
        }
    }
    cfg
}
