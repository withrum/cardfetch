use crate::config::{BorderStyle, CardConfig, Module};
use crate::info::{SystemInfo, UsageInfo};
use std::mem::MaybeUninit;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub const RESET: &str = "\x1b[0m";

struct BorderChars {
    tl: char,
    tr: char,
    bl: char,
    br: char,
    h: char,
    v: char,
    ml: char,
    mr: char,
}

impl BorderChars {
    fn for_style(style: BorderStyle) -> Option<Self> {
        match style {
            BorderStyle::Rounded => Some(BorderChars {
                tl: '╭',
                tr: '╮',
                bl: '╰',
                br: '╯',
                h: '─',
                v: '│',
                ml: '├',
                mr: '┤',
            }),
            BorderStyle::Sharp => Some(BorderChars {
                tl: '┌',
                tr: '┐',
                bl: '└',
                br: '┘',
                h: '─',
                v: '│',
                ml: '├',
                mr: '┤',
            }),
            BorderStyle::Double => Some(BorderChars {
                tl: '╔',
                tr: '╗',
                bl: '╚',
                br: '╝',
                h: '═',
                v: '║',
                ml: '╠',
                mr: '╣',
            }),
            BorderStyle::Heavy => Some(BorderChars {
                tl: '┏',
                tr: '┓',
                bl: '┗',
                br: '┛',
                h: '━',
                v: '┃',
                ml: '┣',
                mr: '┫',
            }),
            BorderStyle::Ascii => Some(BorderChars {
                tl: '+',
                tr: '+',
                bl: '+',
                br: '+',
                h: '-',
                v: '|',
                ml: '+',
                mr: '+',
            }),
            BorderStyle::None => None,
        }
    }
}

struct CardRow {
    icon: &'static str,
    icon_color: u8,
    label: &'static str,
    plain_value: String,
    colored_value: String,
    plain_value_width: usize,
}

fn format_usage_plain(u: UsageInfo, decimals: usize) -> String {
    if decimals == 2 {
        format!(
            "{:.2} GiB / {:.2} GiB ({:.0}%)",
            u.used_gib, u.total_gib, u.pct
        )
    } else {
        format!(
            "{:.1} GiB / {:.1} GiB ({:.0}%)",
            u.used_gib, u.total_gib, u.pct
        )
    }
}

fn render_bar(pct: f64, width: usize, ascii: bool, no_color: bool) -> (String, String, usize) {
    let clamped = pct.clamp(0.0, 100.0);
    let filled = ((clamped / 100.0) * width as f64).round() as usize;
    let empty = width.saturating_sub(filled);

    let (fill_ch, empty_ch, prefix, suffix) = if ascii {
        ('#', '-', "[", "]")
    } else {
        ('▓', '░', "", "")
    };

    let filled_str = fill_ch.to_string().repeat(filled);
    let empty_str = empty_ch.to_string().repeat(empty);
    let plain = format!("{}{}{}{}", prefix, filled_str, empty_str, suffix);
    let bar_width = plain.width();

    if no_color {
        return (plain.clone(), plain, bar_width);
    }

    let color = if clamped >= 85.0 {
        "\x1b[31m"
    } else if clamped >= 60.0 {
        "\x1b[33m"
    } else {
        "\x1b[32m"
    };
    let colored = format!(
        "{}{}{}{}\x1b[90m{}{}{}",
        prefix, color, filled_str, RESET, empty_str, RESET, suffix
    );
    (plain, colored, bar_width)
}

fn make_usage_row(
    icon: &'static str,
    icon_color: u8,
    label: &'static str,
    usage: Option<UsageInfo>,
    decimals: usize,
    config: &CardConfig,
) -> CardRow {
    let Some(u) = usage else {
        return CardRow {
            icon,
            icon_color,
            label,
            plain_value: "unknown".to_string(),
            colored_value: "unknown".to_string(),
            plain_value_width: 7,
        };
    };

    let text = format_usage_plain(u, decimals);
    if !config.show_bars {
        let w = text.width();
        return CardRow {
            icon,
            icon_color,
            label,
            plain_value: text.clone(),
            colored_value: text,
            plain_value_width: w,
        };
    }

    let (bar_plain, bar_colored, bar_width) =
        render_bar(u.pct, 10, config.ascii_mode, config.no_color);
    let plain_value = format!("{} {}", bar_plain, text);
    let colored_value = format!("{} {}", bar_colored, text);
    let plain_value_width = bar_width + 1 + text.width();

    CardRow {
        icon,
        icon_color,
        label,
        plain_value,
        colored_value,
        plain_value_width,
    }
}

fn make_text_row(
    icon: &'static str,
    icon_color: u8,
    label: &'static str,
    value: String,
) -> CardRow {
    let w = value.width();
    CardRow {
        icon,
        icon_color,
        label,
        plain_value: value.clone(),
        colored_value: value,
        plain_value_width: w,
    }
}

fn build_rows(info: &SystemInfo, config: &CardConfig) -> Vec<CardRow> {
    let mut rows = Vec::with_capacity(config.modules.len());
    for &module in &config.modules {
        match module {
            Module::Os => rows.push(make_text_row(
                info.distro.icon,
                info.distro.ansi_color,
                "os",
                info.distro.name.clone(),
            )),
            Module::Kernel => rows.push(make_text_row("󰒋", 5, "kernel", info.kernel.clone())),
            Module::Uptime => rows.push(make_text_row("󰔟", 3, "uptime", info.uptime.clone())),
            Module::Wm => rows.push(make_text_row("󰧨", 2, "wm", info.wm.clone())),
            Module::Shell => rows.push(make_text_row("󰞷", 6, "shell", info.shell.clone())),
            Module::Terminal => rows.push(make_text_row("󰆍", 4, "term", info.terminal.clone())),
            Module::Cpu => rows.push(make_text_row("󰻠", 1, "cpu", info.cpu.clone())),
            Module::Packages => rows.push(make_text_row("󰏖", 5, "pkgs", info.packages.clone())),
            Module::Memory => {
                rows.push(make_usage_row("󰍛", 3, "memory", info.memory, 2, config));
            }
            Module::Disk => {
                rows.push(make_usage_row("󰋊", 4, "disk", info.disk, 1, config));
            }
            Module::Battery => {
                if let Some(ref bat) = info.battery {
                    rows.push(make_text_row("󰁹", 2, "battery", bat.clone()));
                }
            }
            Module::Ip => rows.push(make_text_row("󰩟", 6, "ip", info.ip.clone())),
            Module::Load => rows.push(make_text_row("󰓅", 3, "load", info.load.clone())),
        }
    }
    rows
}

fn get_terminal_width() -> Option<usize> {
    let mut ws = MaybeUninit::<libc::winsize>::uninit();
    let rc = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, ws.as_mut_ptr()) };
    if rc == 0 {
        let ws = unsafe { ws.assume_init() };
        if ws.ws_col > 0 {
            return Some(ws.ws_col as usize);
        }
    }
    None
}

fn truncate_to_width(s: &str, max_width: usize, ascii: bool) -> String {
    if s.width() <= max_width {
        return s.to_string();
    }
    let ellipsis = if ascii { "..." } else { "…" };
    let ellipsis_w = ellipsis.width();
    if max_width <= ellipsis_w {
        return ellipsis.chars().take(max_width).collect();
    }
    let limit = max_width - ellipsis_w;
    let mut out = String::new();
    let mut used = 0;
    for ch in s.chars() {
        let cw = ch.width().unwrap_or(0);
        if used + cw > limit {
            break;
        }
        out.push(ch);
        used += cw;
    }
    out.push_str(ellipsis);
    out
}

pub fn render_card(info: &SystemInfo, config: &CardConfig) -> String {
    render_card_with_width(info, config, get_terminal_width())
}

pub fn render_card_with_width(
    info: &SystemInfo,
    config: &CardConfig,
    term_width: Option<usize>,
) -> String {
    let rows = build_rows(info, config);
    let box_chars = BorderChars::for_style(config.border_style);
    let border = if config.no_color {
        ""
    } else {
        config.border_color.ansi_code()
    };
    let reset = if config.no_color { "" } else { RESET };

    let label_col_width = 7;
    let icon_prefix_width = |r: &CardRow| {
        if config.show_icons {
            r.icon.width() + 2
        } else {
            0
        }
    };

    let max_row_width = rows
        .iter()
        .map(|r| icon_prefix_width(r) + label_col_width + 2 + r.plain_value_width)
        .max()
        .unwrap_or(30);

    let title_plain = format!("{}@{}", info.user, info.host);
    let title_width = title_plain.width();
    let dots_width = 15; // 8 dots + 7 spaces

    let min_inner_width = 38;
    let mut inner_width = max_row_width.max(min_inner_width);
    if config.show_palette {
        inner_width = inner_width.max(dots_width);
    }
    if config.show_title {
        inner_width = inner_width.max(title_width);
    }

    // Clamp card width to terminal width if available
    if let Some(tw) = term_width {
        let chrome = if box_chars.is_some() { 6 } else { 0 }; // "│  " + "  │"
        if tw > chrome + 10 {
            let max_inner = tw - chrome;
            inner_width = inner_width.min(max_inner);
        }
    }

    let mut out = String::new();
    let dot_char = if config.ascii_mode { '*' } else { '●' };

    let push_border_line = |out: &mut String, left: char, fill: char, right: char| {
        out.push_str(border);
        out.push(left);
        out.push_str(&fill.to_string().repeat(inner_width + 4));
        out.push(right);
        out.push_str(reset);
        out.push('\n');
    };

    let push_row_frame_start = |out: &mut String| {
        if let Some(bc) = &box_chars {
            out.push_str(border);
            out.push(bc.v);
            out.push_str(reset);
            out.push_str("  ");
        }
    };

    let push_row_frame_end = |out: &mut String, pad: usize| {
        if let Some(bc) = &box_chars {
            out.push_str(&" ".repeat(pad));
            out.push_str("  ");
            out.push_str(border);
            out.push(bc.v);
            out.push_str(reset);
        }
        out.push('\n');
    };

    // Top border
    if let Some(bc) = &box_chars {
        push_border_line(&mut out, bc.tl, bc.h, bc.tr);
    }

    // Title
    if config.show_title {
        let display_title = truncate_to_width(&title_plain, inner_width, config.ascii_mode);
        let display_title_w = display_title.width();
        let title_pad = inner_width.saturating_sub(display_title_w);

        push_row_frame_start(&mut out);
        if config.no_color {
            out.push_str(&display_title);
        } else if let Some((u, h)) = display_title.split_once('@') {
            out.push_str(&format!(
                "\x1b[1;32m{}\x1b[0m\x1b[90m@\x1b[0m\x1b[1;36m{}\x1b[0m",
                u, h
            ));
        } else {
            out.push_str(&format!("\x1b[1;32m{}\x1b[0m", display_title));
        }
        push_row_frame_end(&mut out, title_pad);

        if let Some(bc) = &box_chars {
            push_border_line(&mut out, bc.ml, bc.h, bc.mr);
        } else {
            out.push_str(&"-".repeat(display_title_w.max(12)));
            out.push('\n');
        }
    }

    // Rows
    for row in &rows {
        let prefix_w = icon_prefix_width(row) + label_col_width + 2;
        let max_val_w = inner_width.saturating_sub(prefix_w);

        let (val_str, val_w) = if row.plain_value_width > max_val_w {
            let truncated = truncate_to_width(&row.plain_value, max_val_w, config.ascii_mode);
            let w = truncated.width();
            (truncated, w)
        } else if config.no_color {
            (row.plain_value.clone(), row.plain_value_width)
        } else {
            (row.colored_value.clone(), row.plain_value_width)
        };

        let row_content_w = prefix_w + val_w;
        let row_pad = inner_width.saturating_sub(row_content_w);

        let label_pad_count = label_col_width.saturating_sub(row.label.width());
        let label_formatted = if config.no_color {
            format!("{}{}", row.label, " ".repeat(label_pad_count))
        } else {
            format!("\x1b[1m{}\x1b[0m{}", row.label, " ".repeat(label_pad_count))
        };

        push_row_frame_start(&mut out);
        if config.show_icons {
            if config.no_color {
                out.push_str(row.icon);
            } else {
                out.push_str(&format!(
                    "\x1b[{}m{}\x1b[0m",
                    30 + (row.icon_color % 8),
                    row.icon
                ));
            }
            out.push_str("  ");
        }
        out.push_str(&label_formatted);
        out.push_str("  ");
        out.push_str(&val_str);
        push_row_frame_end(&mut out, row_pad);
    }

    // Palette section
    if config.show_palette {
        if let Some(bc) = &box_chars {
            out.push_str(border);
            out.push(bc.v);
            out.push_str(reset);
            out.push_str(&" ".repeat(inner_width + 4));
            out.push_str(border);
            out.push(bc.v);
            out.push_str(reset);
            out.push('\n');
        } else {
            out.push('\n');
        }

        let dots_left_pad = inner_width.saturating_sub(dots_width) / 2;
        let dots_right_pad = inner_width.saturating_sub(dots_width + dots_left_pad);

        let render_dots = |base: u8| -> String {
            let mut s = String::new();
            for i in 0..8 {
                if config.no_color {
                    s.push(dot_char);
                } else {
                    s.push_str(&format!("\x1b[{}m{}\x1b[0m", base + i, dot_char));
                }
                if i < 7 {
                    s.push(' ');
                }
            }
            s
        };

        let left_spaces = if box_chars.is_some() {
            " ".repeat(dots_left_pad)
        } else {
            String::new()
        };

        push_row_frame_start(&mut out);
        out.push_str(&left_spaces);
        out.push_str(&render_dots(30));
        push_row_frame_end(&mut out, dots_right_pad);

        if config.show_bright_palette {
            push_row_frame_start(&mut out);
            out.push_str(&left_spaces);
            out.push_str(&render_dots(90));
            push_row_frame_end(&mut out, dots_right_pad);
        }
    }

    // Bottom border
    if let Some(bc) = &box_chars {
        push_border_line(&mut out, bc.bl, bc.h, bc.br);
    }

    out
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn json_opt_str(val: &Option<String>) -> String {
    match val {
        Some(s) => format!("\"{}\"", json_escape(s)),
        None => "null".to_string(),
    }
}

fn json_usage(val: Option<UsageInfo>) -> String {
    match val {
        Some(u) => format!(
            "{{\"used_gib\":{:.2},\"total_gib\":{:.2},\"percent\":{:.1}}}",
            u.used_gib, u.total_gib, u.pct
        ),
        None => "null".to_string(),
    }
}

pub fn render_json(info: &SystemInfo) -> String {
    format!(
        "{{\n  \"user\": \"{}\",\n  \"host\": \"{}\",\n  \"os\": \"{}\",\n  \"kernel\": \"{}\",\n  \"uptime\": \"{}\",\n  \"wm\": \"{}\",\n  \"shell\": \"{}\",\n  \"terminal\": \"{}\",\n  \"cpu\": \"{}\",\n  \"packages\": \"{}\",\n  \"memory\": {},\n  \"disk\": {},\n  \"battery\": {},\n  \"ip\": \"{}\",\n  \"load\": \"{}\"\n}}\n",
        json_escape(&info.user),
        json_escape(&info.host),
        json_escape(&info.distro.name),
        json_escape(&info.kernel),
        json_escape(&info.uptime),
        json_escape(&info.wm),
        json_escape(&info.shell),
        json_escape(&info.terminal),
        json_escape(&info.cpu),
        json_escape(&info.packages),
        json_usage(info.memory),
        json_usage(info.disk),
        json_opt_str(&info.battery),
        json_escape(&info.ip),
        json_escape(&info.load),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::info::Distro;

    fn sample_info() -> SystemInfo {
        SystemInfo {
            user: "alice".to_string(),
            host: "workstation".to_string(),
            distro: Distro {
                name: "EndeavourOS Linux".to_string(),
                icon: "",
                ansi_color: 5,
            },
            kernel: "6.12.1-zen".to_string(),
            uptime: "2h 15m".to_string(),
            wm: "Hyprland".to_string(),
            shell: "zsh".to_string(),
            terminal: "kitty".to_string(),
            cpu: "AMD Ryzen 7 (16)".to_string(),
            packages: "900 (pacman)".to_string(),
            memory: Some(UsageInfo {
                used_gib: 6.50,
                total_gib: 16.00,
                pct: 40.6,
            }),
            disk: Some(UsageInfo {
                used_gib: 120.5,
                total_gib: 200.0,
                pct: 60.2,
            }),
            battery: Some("84% (Discharging)".to_string()),
            ip: "192.168.1.42".to_string(),
            load: "0.42, 0.35, 0.28".to_string(),
        }
    }

    #[test]
    fn render_default_card() {
        let info = sample_info();
        let cfg = CardConfig::default();
        let out = render_card_with_width(&info, &cfg, None);
        assert!(out.contains('╭'));
        assert!(out.contains('╰'));
        assert!(out.contains("alice"));
        assert!(out.contains("workstation"));
        assert!(out.contains("EndeavourOS Linux"));
        assert!(out.contains("6.50 GiB / 16.00 GiB (41%)"));
        assert!(out.contains('●'));
    }

    #[test]
    fn render_border_styles() {
        let info = sample_info();

        let mut cfg = CardConfig {
            border_style: BorderStyle::Sharp,
            no_color: true,
            ..CardConfig::default()
        };
        assert!(render_card_with_width(&info, &cfg, None).contains('┌'));

        cfg.border_style = BorderStyle::Double;
        assert!(render_card_with_width(&info, &cfg, None).contains('╔'));

        cfg.border_style = BorderStyle::Heavy;
        assert!(render_card_with_width(&info, &cfg, None).contains('┏'));

        cfg.border_style = BorderStyle::Ascii;
        assert!(render_card_with_width(&info, &cfg, None).contains('+'));

        cfg.border_style = BorderStyle::None;
        let none_out = render_card_with_width(&info, &cfg, None);
        assert!(!none_out.contains('│'));
        assert!(!none_out.contains('╭'));
    }

    #[test]
    fn render_no_color_and_no_icons_and_no_palette() {
        let info = sample_info();
        let cfg = CardConfig {
            no_color: true,
            show_icons: false,
            show_palette: false,
            ..CardConfig::default()
        };
        let out = render_card_with_width(&info, &cfg, None);
        assert!(!out.contains("\x1b["));
        assert!(!out.contains('●'));
        assert!(!out.contains(""));
    }

    #[test]
    fn render_ascii_and_bars() {
        let info = sample_info();
        let cfg = CardConfig {
            ascii_mode: true,
            show_icons: false,
            border_style: BorderStyle::Ascii,
            show_bars: true,
            no_color: true,
            ..CardConfig::default()
        };
        let out = render_card_with_width(&info, &cfg, None);
        assert!(out.contains('['));
        assert!(out.contains('#'));
        assert!(out.contains('*'));
        assert!(!out.contains('▓'));
    }

    #[test]
    fn render_truncates_for_narrow_terminal() {
        let mut info = sample_info();
        info.cpu = "A very long processor model name that should be truncated cleanly".to_string();
        let cfg = CardConfig {
            no_color: true,
            modules: vec![Module::Cpu],
            ..CardConfig::default()
        };
        let out = render_card_with_width(&info, &cfg, Some(36));
        assert!(out.contains('…'));
        for line in out.lines() {
            assert!(line.width() <= 36, "line too wide: {}", line);
        }
    }

    #[test]
    fn render_json_escapes_strings() {
        let mut info = sample_info();
        info.distro.name = "My \"Linux\" \\ OS".to_string();
        let json = render_json(&info);
        assert!(json.contains("\"os\": \"My \\\"Linux\\\" \\\\ OS\""));
        assert!(json.contains("\"battery\": \"84% (Discharging)\""));
        assert!(json.contains("\"used_gib\":6.50"));
    }
}
