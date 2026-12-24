use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderColor {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    Gray,
}

impl BorderColor {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "black" => Some(BorderColor::Black),
            "red" => Some(BorderColor::Red),
            "green" => Some(BorderColor::Green),
            "yellow" => Some(BorderColor::Yellow),
            "blue" => Some(BorderColor::Blue),
            "magenta" | "purple" => Some(BorderColor::Magenta),
            "cyan" => Some(BorderColor::Cyan),
            "white" => Some(BorderColor::White),
            "gray" | "grey" | "dim" => Some(BorderColor::Gray),
            _ => None,
        }
    }

    pub fn ansi_code(&self) -> &'static str {
        match self {
            BorderColor::Black => "\x1b[30m",
            BorderColor::Red => "\x1b[31m",
            BorderColor::Green => "\x1b[32m",
            BorderColor::Yellow => "\x1b[33m",
            BorderColor::Blue => "\x1b[34m",
            BorderColor::Magenta => "\x1b[35m",
            BorderColor::Cyan => "\x1b[36m",
            BorderColor::White => "\x1b[37m",
            BorderColor::Gray => "\x1b[90m",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderStyle {
    Rounded,
    Sharp,
    Double,
    Heavy,
    Ascii,
    None,
}

impl BorderStyle {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "rounded" => Some(BorderStyle::Rounded),
            "sharp" | "square" => Some(BorderStyle::Sharp),
            "double" => Some(BorderStyle::Double),
            "heavy" | "thick" | "bold" => Some(BorderStyle::Heavy),
            "ascii" => Some(BorderStyle::Ascii),
            "none" => Some(BorderStyle::None),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Module {
    Os,
    Kernel,
    Uptime,
    Wm,
    Shell,
    Terminal,
    Cpu,
    Packages,
    Memory,
    Disk,
    Battery,
    Ip,
    Load,
}

impl Module {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "os" | "distro" => Some(Module::Os),
            "kernel" => Some(Module::Kernel),
            "uptime" => Some(Module::Uptime),
            "wm" | "de" => Some(Module::Wm),
            "shell" => Some(Module::Shell),
            "terminal" | "term" => Some(Module::Terminal),
            "cpu" => Some(Module::Cpu),
            "pkgs" | "packages" => Some(Module::Packages),
            "memory" | "mem" | "ram" => Some(Module::Memory),
            "disk" => Some(Module::Disk),
            "battery" | "bat" => Some(Module::Battery),
            "ip" | "local_ip" => Some(Module::Ip),
            "load" | "loadavg" => Some(Module::Load),
            _ => None,
        }
    }

    pub fn default_modules() -> Vec<Module> {
        vec![
            Module::Os,
            Module::Kernel,
            Module::Uptime,
            Module::Wm,
            Module::Shell,
            Module::Packages,
            Module::Memory,
            Module::Disk,
        ]
    }

    pub fn all_modules() -> Vec<Module> {
        vec![
            Module::Os,
            Module::Kernel,
            Module::Uptime,
            Module::Wm,
            Module::Shell,
            Module::Terminal,
            Module::Cpu,
            Module::Packages,
            Module::Memory,
            Module::Disk,
            Module::Battery,
            Module::Ip,
            Module::Load,
        ]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardConfig {
    pub show_title: bool,
    pub border_color: BorderColor,
    pub border_style: BorderStyle,
    pub show_palette: bool,
    pub show_bright_palette: bool,
    pub show_icons: bool,
    pub ascii_mode: bool,
    pub no_color: bool,
    pub show_bars: bool,
    pub json: bool,
    pub disk_path: String,
    pub modules: Vec<Module>,
}

impl Default for CardConfig {
    fn default() -> Self {
        CardConfig {
            show_title: true,
            border_color: BorderColor::Gray,
            border_style: BorderStyle::Rounded,
            show_palette: true,
            show_bright_palette: false,
            show_icons: true,
            ascii_mode: false,
            no_color: false,
            show_bars: false,
            json: false,
            disk_path: "/".to_string(),
            modules: Module::default_modules(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum CliAction {
    Run,
    Help,
    Version,
}

fn parse_bool(s: &str) -> Option<bool> {
    match s.trim().to_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

pub fn parse_modules_list(s: &str) -> Result<Vec<Module>, String> {
    let mut modules = Vec::new();
    for part in s.split(|c: char| c == ',' || c.is_whitespace()) {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.eq_ignore_ascii_case("all") {
            modules.extend(Module::all_modules());
            continue;
        }
        match Module::parse(trimmed) {
            Some(m) => modules.push(m),
            None => {
                return Err(format!(
                    "unknown module '{}' (valid: all, os, kernel, uptime, wm, shell, terminal, cpu, pkgs, memory, disk, battery, ip, load)",
                    trimmed
                ));
            }
        }
    }
    if modules.is_empty() {
        return Err("modules list cannot be empty".to_string());
    }
    Ok(modules)
}

pub fn parse_config_str(config: &mut CardConfig, content: &str) -> Result<(), String> {
    for (idx, raw_line) in content.lines().enumerate() {
        let line_num = idx + 1;
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("config line {}: expected key = value", line_num));
        };
        let key = k.trim().to_lowercase();
        let val = v.trim().trim_matches('"').trim_matches('\'');

        match key.as_str() {
            "border" | "border_color" => {
                config.border_color = BorderColor::parse(val).ok_or_else(|| {
                    format!("config line {}: invalid border color '{}'", line_num, val)
                })?;
            }
            "style" | "border_style" => {
                config.border_style = BorderStyle::parse(val).ok_or_else(|| {
                    format!("config line {}: invalid border style '{}'", line_num, val)
                })?;
            }
            "title" => {
                config.show_title = parse_bool(val).ok_or_else(|| {
                    format!("config line {}: invalid boolean '{}'", line_num, val)
                })?;
            }
            "palette" => {
                config.show_palette = parse_bool(val).ok_or_else(|| {
                    format!("config line {}: invalid boolean '{}'", line_num, val)
                })?;
            }
            "palette_all" => {
                config.show_bright_palette = parse_bool(val).ok_or_else(|| {
                    format!("config line {}: invalid boolean '{}'", line_num, val)
                })?;
            }
            "icons" => {
                config.show_icons = parse_bool(val).ok_or_else(|| {
                    format!("config line {}: invalid boolean '{}'", line_num, val)
                })?;
            }
            "ascii" => {
                config.ascii_mode = parse_bool(val).ok_or_else(|| {
                    format!("config line {}: invalid boolean '{}'", line_num, val)
                })?;
                if config.ascii_mode {
                    config.show_icons = false;
                }
            }
            "no_color" => {
                config.no_color = parse_bool(val).ok_or_else(|| {
                    format!("config line {}: invalid boolean '{}'", line_num, val)
                })?;
            }
            "bars" => {
                config.show_bars = parse_bool(val).ok_or_else(|| {
                    format!("config line {}: invalid boolean '{}'", line_num, val)
                })?;
            }
            "disk" => {
                if val.is_empty() {
                    return Err(format!(
                        "config line {}: disk path cannot be empty",
                        line_num
                    ));
                }
                config.disk_path = val.to_string();
            }
            "modules" => {
                config.modules = parse_modules_list(val)
                    .map_err(|e| format!("config line {}: {}", line_num, e))?;
            }
            _ => {
                return Err(format!("config line {}: unknown key '{}'", line_num, key));
            }
        }
    }
    Ok(())
}

pub fn default_config_path() -> Option<PathBuf> {
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME")
        && !xdg.trim().is_empty()
    {
        return Some(PathBuf::from(xdg).join("cardfetch").join("config"));
    }
    if let Ok(home) = env::var("HOME")
        && !home.trim().is_empty()
    {
        return Some(PathBuf::from(home).join(".config/cardfetch/config"));
    }
    None
}

pub fn load_config_file(path: &PathBuf, config: &mut CardConfig) -> Result<(), String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("failed to read config '{}': {}", path.display(), e))?;
    parse_config_str(config, &content)
}

/// Extract the value of `-c <path>` / `--config <path>` / `--config=<path>` before full CLI parse.
pub fn find_config_arg(args: &[String]) -> Result<Option<PathBuf>, String> {
    let mut i = 1;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "-c" || arg == "--config" {
            if i + 1 >= args.len() {
                return Err(format!("option '{}' requires a file path", arg));
            }
            return Ok(Some(PathBuf::from(&args[i + 1])));
        }
        if let Some(val) = arg.strip_prefix("--config=") {
            if val.is_empty() {
                return Err("option '--config=' requires a file path".to_string());
            }
            return Ok(Some(PathBuf::from(val)));
        }
        i += 1;
    }
    Ok(None)
}

pub fn parse_cli(
    args: &[String],
    config: &mut CardConfig,
    env_border: Option<&str>,
    env_no_color: bool,
    is_tty: bool,
) -> Result<CliAction, String> {
    if let Some(val) = env_border
        && !val.trim().is_empty()
    {
        config.border_color = BorderColor::parse(val)
            .ok_or_else(|| format!("invalid CARDFETCH_BORDER value '{}'", val))?;
    }

    if env_no_color || !is_tty {
        config.no_color = true;
    }

    let mut style_explicit = false;
    let mut ascii_flag = false;

    let mut i = 1;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "-h" | "--help" => return Ok(CliAction::Help),
            "-v" | "--version" => return Ok(CliAction::Version),
            "-t" | "--no-title" => config.show_title = false,
            "-p" | "--palette-all" => {
                config.show_palette = true;
                config.show_bright_palette = true;
            }
            "--no-palette" => {
                config.show_palette = false;
                config.show_bright_palette = false;
            }
            "--no-icons" => config.show_icons = false,
            "--ascii" => {
                config.ascii_mode = true;
                config.show_icons = false;
                ascii_flag = true;
            }
            "--no-color" => config.no_color = true,
            "--bars" => config.show_bars = true,
            "--json" => config.json = true,
            "-b" | "--border" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| format!("option '{}' requires a color value", arg))?;
                config.border_color = BorderColor::parse(val).ok_or_else(|| {
                    format!(
                        "invalid border color '{}' (valid: black, red, green, yellow, blue, magenta, purple, cyan, white, gray, grey, dim)",
                        val
                    )
                })?;
            }
            a if a.starts_with("--border=") => {
                let val = &a["--border=".len()..];
                config.border_color = BorderColor::parse(val).ok_or_else(|| {
                    format!(
                        "invalid border color '{}' (valid: black, red, green, yellow, blue, magenta, purple, cyan, white, gray, grey, dim)",
                        val
                    )
                })?;
            }
            "-s" | "--style" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| format!("option '{}' requires a style value", arg))?;
                config.border_style = BorderStyle::parse(val).ok_or_else(|| {
                    format!(
                        "invalid border style '{}' (valid: rounded, sharp, double, heavy, ascii, none)",
                        val
                    )
                })?;
                style_explicit = true;
            }
            a if a.starts_with("--style=") => {
                let val = &a["--style=".len()..];
                config.border_style = BorderStyle::parse(val).ok_or_else(|| {
                    format!(
                        "invalid border style '{}' (valid: rounded, sharp, double, heavy, ascii, none)",
                        val
                    )
                })?;
                style_explicit = true;
            }
            "-d" | "--disk" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| format!("option '{}' requires a mount path", arg))?;
                if val.is_empty() {
                    return Err(format!("option '{}' path cannot be empty", arg));
                }
                config.disk_path = val.clone();
            }
            a if a.starts_with("--disk=") => {
                let val = &a["--disk=".len()..];
                if val.is_empty() {
                    return Err("option '--disk=' path cannot be empty".to_string());
                }
                config.disk_path = val.to_string();
            }
            "-m" | "--modules" => {
                let mut parts = Vec::new();
                while let Some(next) = args.get(i + 1) {
                    if next.starts_with('-') {
                        break;
                    }
                    i += 1;
                    parts.push(next.as_str());
                }
                if parts.is_empty() {
                    return Err(format!("option '{}' requires a module list", arg));
                }
                config.modules = parse_modules_list(&parts.join(","))?;
            }
            a if a.starts_with("--modules=") => {
                let mut parts = vec![&a["--modules=".len()..]];
                while let Some(next) = args.get(i + 1) {
                    if next.starts_with('-') {
                        break;
                    }
                    i += 1;
                    parts.push(next.as_str());
                }
                config.modules = parse_modules_list(&parts.join(","))?;
            }
            "-c" | "--config" => {
                i += 1;
                if i >= args.len() {
                    return Err(format!("option '{}' requires a file path", arg));
                }
            }
            a if a.starts_with("--config=") => {}
            other => {
                return Err(format!("unknown option '{}' (try --help)", other));
            }
        }
        i += 1;
    }

    if ascii_flag && !style_explicit {
        config.border_style = BorderStyle::Ascii;
    }

    Ok(CliAction::Run)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(args: &[&str]) -> Vec<String> {
        args.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn border_color_aliases() {
        assert_eq!(BorderColor::parse("purple"), Some(BorderColor::Magenta));
        assert_eq!(BorderColor::parse("grey"), Some(BorderColor::Gray));
        assert_eq!(BorderColor::parse("dim"), Some(BorderColor::Gray));
        assert_eq!(BorderColor::parse("BLACK"), Some(BorderColor::Black));
        assert_eq!(BorderColor::parse("neon"), None);
    }

    #[test]
    fn parse_config_str_full() {
        let mut cfg = CardConfig::default();
        let input = r#"
            # comment
            border = cyan
            style = "double"
            title = false
            palette = true
            palette_all = true
            icons = false
            bars = true
            disk = /home
            modules = os, cpu, memory, disk
        "#;
        parse_config_str(&mut cfg, input).unwrap();
        assert_eq!(cfg.border_color, BorderColor::Cyan);
        assert_eq!(cfg.border_style, BorderStyle::Double);
        assert!(!cfg.show_title);
        assert!(cfg.show_palette);
        assert!(cfg.show_bright_palette);
        assert!(!cfg.show_icons);
        assert!(cfg.show_bars);
        assert_eq!(cfg.disk_path, "/home");
        assert_eq!(
            cfg.modules,
            vec![Module::Os, Module::Cpu, Module::Memory, Module::Disk]
        );
    }

    #[test]
    fn parse_config_str_errors() {
        let mut cfg = CardConfig::default();
        assert!(parse_config_str(&mut cfg, "invalid_line").is_err());
        assert!(parse_config_str(&mut cfg, "unknown_key = 1").is_err());
        assert!(parse_config_str(&mut cfg, "border = nope").is_err());
        assert!(parse_config_str(&mut cfg, "modules = os,nope").is_err());
    }

    #[test]
    fn cli_precedence_and_flags() {
        let mut cfg = CardConfig::default();
        let args = s(&[
            "cardfetch",
            "-b",
            "green",
            "-s",
            "sharp",
            "--no-title",
            "--no-palette",
            "--bars",
            "--disk=/tmp",
            "-m",
            "os,kernel,load",
        ]);
        let action = parse_cli(&args, &mut cfg, Some("red"), false, true).unwrap();
        assert_eq!(action, CliAction::Run);
        assert_eq!(cfg.border_color, BorderColor::Green);
        assert_eq!(cfg.border_style, BorderStyle::Sharp);
        assert!(!cfg.show_title);
        assert!(!cfg.show_palette);
        assert!(cfg.show_bars);
        assert_eq!(cfg.disk_path, "/tmp");
        assert_eq!(cfg.modules, vec![Module::Os, Module::Kernel, Module::Load]);
        assert!(!cfg.no_color);
    }

    #[test]
    fn cli_ascii_sets_style_unless_explicit() {
        let mut cfg = CardConfig::default();
        parse_cli(&s(&["cardfetch", "--ascii"]), &mut cfg, None, false, true).unwrap();
        assert!(cfg.ascii_mode);
        assert!(!cfg.show_icons);
        assert_eq!(cfg.border_style, BorderStyle::Ascii);

        let mut cfg2 = CardConfig::default();
        parse_cli(
            &s(&["cardfetch", "--ascii", "--style", "heavy"]),
            &mut cfg2,
            None,
            false,
            true,
        )
        .unwrap();
        assert!(cfg2.ascii_mode);
        assert_eq!(cfg2.border_style, BorderStyle::Heavy);
    }

    #[test]
    fn cli_no_color_and_pipe() {
        let mut cfg = CardConfig::default();
        parse_cli(&s(&["cardfetch"]), &mut cfg, None, true, true).unwrap();
        assert!(cfg.no_color);

        let mut cfg2 = CardConfig::default();
        parse_cli(&s(&["cardfetch"]), &mut cfg2, None, false, false).unwrap();
        assert!(cfg2.no_color);
    }

    #[test]
    fn cli_errors() {
        let mut cfg = CardConfig::default();
        assert!(parse_cli(&s(&["cardfetch", "--wat"]), &mut cfg, None, false, true).is_err());
        assert!(parse_cli(&s(&["cardfetch", "-b"]), &mut cfg, None, false, true).is_err());
        assert!(
            parse_cli(
                &s(&["cardfetch", "-b", "nope"]),
                &mut cfg,
                None,
                false,
                true
            )
            .is_err()
        );
        assert!(
            parse_cli(
                &s(&["cardfetch", "-s", "nope"]),
                &mut cfg,
                None,
                false,
                true
            )
            .is_err()
        );
        assert!(parse_cli(&s(&["cardfetch", "--disk="]), &mut cfg, None, false, true).is_err());
    }

    #[test]
    fn cli_modules_flexible_separators_and_all() {
        let mut cfg = CardConfig::default();
        parse_cli(
            &s(&["cardfetch", "-m", "os,", "kernel,", "cpu", "-b", "cyan"]),
            &mut cfg,
            None,
            false,
            true,
        )
        .unwrap();
        assert_eq!(cfg.modules, vec![Module::Os, Module::Kernel, Module::Cpu]);
        assert_eq!(cfg.border_color, BorderColor::Cyan);

        let mut cfg2 = CardConfig::default();
        parse_cli(
            &s(&["cardfetch", "-m", "os", "kernel", "cpu"]),
            &mut cfg2,
            None,
            false,
            true,
        )
        .unwrap();
        assert_eq!(cfg2.modules, vec![Module::Os, Module::Kernel, Module::Cpu]);

        let mut cfg3 = CardConfig::default();
        parse_cli(
            &s(&["cardfetch", "--modules=os,", "kernel"]),
            &mut cfg3,
            None,
            false,
            true,
        )
        .unwrap();
        assert_eq!(cfg3.modules, vec![Module::Os, Module::Kernel]);

        let mut cfg4 = CardConfig::default();
        parse_cli(
            &s(&["cardfetch", "-m", "all"]),
            &mut cfg4,
            None,
            false,
            true,
        )
        .unwrap();
        assert_eq!(cfg4.modules, Module::all_modules());

        let mut cfg5 = CardConfig::default();
        assert!(
            parse_cli(
                &s(&["cardfetch", "-m", "-b", "cyan"]),
                &mut cfg5,
                None,
                false,
                true,
            )
            .is_err()
        );
    }

    #[test]
    fn cli_help_and_version() {
        let mut cfg = CardConfig::default();
        assert_eq!(
            parse_cli(&s(&["cardfetch", "-h"]), &mut cfg, None, false, true).unwrap(),
            CliAction::Help
        );
        assert_eq!(
            parse_cli(&s(&["cardfetch", "--version"]), &mut cfg, None, false, true).unwrap(),
            CliAction::Version
        );
    }
}
