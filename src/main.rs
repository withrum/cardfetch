mod card;
mod config;
mod info;

use card::{render_card, render_json};
use config::{
    CardConfig, CliAction, default_config_path, find_config_arg, load_config_file, parse_cli,
};
use info::SystemInfo;
use std::env;
use std::process;

fn print_help() {
    println!(
        "\x1b[1mcardfetch\x1b[0m - Minimalist & lightning-fast system info card

\x1b[1mUSAGE:\x1b[0m
    cardfetch [OPTIONS]

\x1b[1mOPTIONS:\x1b[0m
    \x1b[36m-b, --border <color>\x1b[0m   Card border color
                           [black, red, green, yellow, blue, magenta, purple, cyan, white, gray, grey, dim]
    \x1b[36m-s, --style <style>\x1b[0m    Border style
                           [rounded, sharp, double, heavy, ascii, none]
    \x1b[36m-m, --modules <list>\x1b[0m   Modules to display (comma/space separated, or 'all')
                           [all, os, kernel, uptime, wm, shell, terminal, cpu, pkgs, memory, disk, battery, ip, load]
    \x1b[36m-d, --disk <path>\x1b[0m      Mount path for disk usage (default: /)
    \x1b[36m-c, --config <path>\x1b[0m    Path to config file (default: ~/.config/cardfetch/config)
    \x1b[36m-t, --no-title\x1b[0m         Hide user@host title header
    \x1b[36m-p, --palette-all\x1b[0m      Show both normal (0-7) and bright (8-15) palette dots
    \x1b[36m--no-palette\x1b[0m           Hide color palette dots
    \x1b[36m--no-icons\x1b[0m             Hide Nerd Font icons
    \x1b[36m--ascii\x1b[0m                Use ASCII borders, markers, and bars (no Nerd Fonts)
    \x1b[36m--no-color\x1b[0m             Disable ANSI color output (also honors NO_COLOR and pipes)
    \x1b[36m--bars\x1b[0m                 Show progress bars for memory and disk usage
    \x1b[36m--json\x1b[0m                 Output system info as JSON
    \x1b[36m-h, --help\x1b[0m             Print this help message
    \x1b[36m-v, --version\x1b[0m          Print version information
"
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut config = CardConfig::default();

    // Load config file (explicit -c/--config or default XDG location)
    let explicit_config = match find_config_arg(&args) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("cardfetch: {}", e);
            process::exit(2);
        }
    };

    if let Some(ref path) = explicit_config {
        if let Err(e) = load_config_file(path, &mut config) {
            eprintln!("cardfetch: {}", e);
            process::exit(2);
        }
    } else if let Some(path) = default_config_path()
        && path.is_file()
        && let Err(e) = load_config_file(&path, &mut config)
    {
        eprintln!("cardfetch: {}", e);
        process::exit(2);
    }

    let env_border = env::var("CARDFETCH_BORDER").ok();
    let env_no_color = env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
    let is_tty = unsafe { libc::isatty(libc::STDOUT_FILENO) } != 0;

    match parse_cli(
        &args,
        &mut config,
        env_border.as_deref(),
        env_no_color,
        is_tty,
    ) {
        Ok(CliAction::Help) => {
            print_help();
            return;
        }
        Ok(CliAction::Version) => {
            println!("cardfetch {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Ok(CliAction::Run) => {}
        Err(e) => {
            eprintln!("cardfetch: {}", e);
            process::exit(2);
        }
    }

    let info = SystemInfo::collect(&config.modules, &config.disk_path, config.json);
    if config.json {
        print!("{}", render_json(&info));
    } else {
        print!("{}", render_card(&info, &config));
    }
}
