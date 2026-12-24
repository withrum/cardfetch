use crate::config::Module;
use std::collections::HashSet;
use std::ffi::{CStr, CString};
use std::fs;
use std::mem::MaybeUninit;
use std::net::Ipv4Addr;
use std::path::Path;
use std::process::Command;
use std::ptr;

pub struct Distro {
    pub name: String,
    pub icon: &'static str,
    pub ansi_color: u8, // ANSI color code 1..7
}

#[derive(Clone, Copy, Debug)]
pub struct UsageInfo {
    pub used_gib: f64,
    pub total_gib: f64,
    pub pct: f64,
}

pub struct SystemInfo {
    pub user: String,
    pub host: String,
    pub distro: Distro,
    pub kernel: String,
    pub uptime: String,
    pub wm: String,
    pub shell: String,
    pub terminal: String,
    pub cpu: String,
    pub packages: String,
    pub memory: Option<UsageInfo>,
    pub disk: Option<UsageInfo>,
    pub battery: Option<String>,
    pub ip: String,
    pub load: String,
}

impl SystemInfo {
    pub fn collect(modules: &[Module], disk_path: &str, collect_all: bool) -> Self {
        let need = |m: Module| collect_all || modules.contains(&m);

        let (user, host) = get_user_and_host();
        let distro = if need(Module::Os) {
            get_distro()
        } else {
            Distro {
                name: String::new(),
                icon: "󰌽",
                ansi_color: 4,
            }
        };
        let kernel = if need(Module::Kernel) {
            get_kernel()
        } else {
            String::new()
        };
        let uptime = if need(Module::Uptime) {
            get_uptime()
        } else {
            String::new()
        };
        let wm = if need(Module::Wm) {
            get_wm()
        } else {
            String::new()
        };
        let shell = if need(Module::Shell) {
            get_shell()
        } else {
            String::new()
        };
        let terminal = if need(Module::Terminal) {
            get_terminal()
        } else {
            String::new()
        };
        let cpu = if need(Module::Cpu) {
            get_cpu()
        } else {
            String::new()
        };
        let packages = if need(Module::Packages) {
            get_packages()
        } else {
            String::new()
        };
        let memory = if need(Module::Memory) {
            get_memory()
        } else {
            None
        };
        let disk = if need(Module::Disk) {
            get_disk(disk_path)
        } else {
            None
        };
        let battery = if need(Module::Battery) {
            get_battery()
        } else {
            None
        };
        let ip = if need(Module::Ip) {
            get_local_ip()
        } else {
            String::new()
        };
        let load = if need(Module::Load) {
            get_load()
        } else {
            String::new()
        };

        SystemInfo {
            user,
            host,
            distro,
            kernel,
            uptime,
            wm,
            shell,
            terminal,
            cpu,
            packages,
            memory,
            disk,
            battery,
            ip,
            load,
        }
    }
}

fn get_user_and_host() -> (String, String) {
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_else(|_| "user".to_string());

    let host = fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|s| s.trim().to_string())
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "localhost".to_string());

    (user, host)
}

fn parse_os_release(content: &str) -> (Option<String>, Option<String>, String, String) {
    let mut pretty_name = None;
    let mut name = None;
    let mut id = None;
    let mut id_like = None;

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            let v = v.trim().trim_matches('"').trim_matches('\'');
            match k {
                "PRETTY_NAME" => pretty_name = Some(v.to_string()),
                "NAME" => name = Some(v.to_string()),
                "ID" => id = Some(v.to_lowercase()),
                "ID_LIKE" => id_like = Some(v.to_lowercase()),
                _ => {}
            }
        }
    }

    (
        pretty_name,
        name,
        id.unwrap_or_default(),
        id_like.unwrap_or_default(),
    )
}

fn get_distro() -> Distro {
    let mut pretty_name = None;
    let mut name = None;
    let mut id_str = String::new();
    let mut like_str = String::new();

    for path in ["/etc/os-release", "/usr/lib/os-release"] {
        if let Ok(content) = fs::read_to_string(path) {
            let (p, n, id, like) = parse_os_release(&content);
            pretty_name = p;
            name = n;
            id_str = id;
            like_str = like;
            if pretty_name.is_some() || name.is_some() {
                break;
            }
        }
    }

    let os_name = pretty_name.or(name).unwrap_or_else(|| "Linux".to_string());
    let (icon, ansi_color) = match_distro_icon(&id_str, &like_str);

    Distro {
        name: os_name,
        icon,
        ansi_color,
    }
}

/// Static distro lookup table: (keyword, nerd-font icon, ANSI color 1-7).
const DISTRO_TABLE: &[(&str, &str, u8)] = &[
    // Arch-family
    ("endeavouros", "", 5),
    ("cachyos", "󰣇", 6),
    ("garuda", "󰱫", 1),
    ("artix", "󰣄", 6),
    ("manjaro", "󱘊", 2),
    ("arcolinux", "󰣅", 4),
    ("archlabs", "󰣆", 6),
    ("arch", "󰣇", 6),
    // Fedora-based / Ubuntu-family
    ("bazzite", "󰣛", 4),
    ("nobara", "󰣛", 1),
    ("pop", "󰣡", 6),
    ("mint", "󰣭", 2),
    ("elementary", "󰣥", 4),
    ("zorin", "󰴀", 4),
    ("lubuntu", "󰕈", 4),
    ("kubuntu", "󰕈", 4),
    ("xubuntu", "󰕈", 3),
    ("ubuntu", "󰕈", 3),
    // Debian-family
    ("kali", "󰠲", 4),
    ("parrot", "󰠲", 6),
    ("mx", "󰣚", 1),
    ("devuan", "󰣚", 1),
    ("raspberry", "󰣚", 1),
    ("debian", "󰣚", 1),
    // Fedora / RHEL-family
    ("fedora", "󰣛", 4),
    ("rhel", "󱄛", 1),
    ("centos", "󰳸", 3),
    ("rocky", "󱄛", 2),
    ("almalinux", "󱄛", 3),
    ("alma", "󱄛", 3),
    ("oracle", "󱄛", 1),
    ("scientific", "󱄛", 1),
    // SUSE-family
    ("opensuse", "󰣧", 2),
    ("suse", "󰣧", 2),
    // Other
    ("nixos", "󱄅", 6),
    ("void", "󰣝", 2),
    ("alpine", "󰣠", 4),
    ("funtoo", "󰣨", 5),
    ("gentoo", "󰣨", 5),
    ("slackware", "󰣰", 4),
    ("solus", "󰣯", 4),
    ("deepin", "󰣣", 4),
    ("mageia", "󰣬", 4),
    ("openmandriva", "󰣬", 4),
    ("clear-linux", "󰣇", 6),
    ("tails", "󰠲", 5),
    ("whonix", "󰠲", 4),
    ("bedrock", "󰌽", 7),
    ("linux", "󰌽", 4),
];

fn match_distro_icon(id: &str, id_like: &str) -> (&'static str, u8) {
    // 1. Exact ID match
    if !id.is_empty() {
        for &(keyword, icon, color) in DISTRO_TABLE {
            if id == keyword {
                return (icon, color);
            }
        }
        // 2. Substring ID match
        for &(keyword, icon, color) in DISTRO_TABLE {
            if id.contains(keyword) {
                return (icon, color);
            }
        }
    }
    // 3. Fallback to ID_LIKE match
    if !id_like.is_empty() {
        for &(keyword, icon, color) in DISTRO_TABLE {
            if id_like.contains(keyword) {
                return (icon, color);
            }
        }
    }
    ("󰌽", 4)
}

fn get_kernel() -> String {
    if let Ok(content) = fs::read_to_string("/proc/sys/kernel/osrelease") {
        let k = content.trim();
        if !k.is_empty() {
            return k.to_string();
        }
    }

    let mut uts = MaybeUninit::<libc::utsname>::uninit();
    if unsafe { libc::uname(uts.as_mut_ptr()) } == 0 {
        let uts = unsafe { uts.assume_init() };
        let release = unsafe { CStr::from_ptr(uts.release.as_ptr()) };
        if let Ok(s) = release.to_str()
            && !s.is_empty()
        {
            return s.to_string();
        }
    }

    "unknown".to_string()
}

fn parse_uptime(content: &str) -> Option<String> {
    let first_token = content.split_whitespace().next()?;
    let sec: f64 = first_token.parse().ok()?;
    let total_secs = sec as u64;
    let days = total_secs / 86400;
    let hours = (total_secs % 86400) / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;

    Some(if days > 0 {
        format!("{}d {}h {}m", days, hours, mins)
    } else if hours > 0 {
        format!("{}h {}m", hours, mins)
    } else if mins > 0 {
        format!("{}m", mins)
    } else {
        format!("{}s", secs)
    })
}

fn get_uptime() -> String {
    fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|c| parse_uptime(&c))
        .unwrap_or_else(|| "unknown".to_string())
}

fn get_wm() -> String {
    if std::env::var("HYPRLAND_INSTANCE_SIGNATURE").is_ok() {
        return "Hyprland".to_string();
    }
    if std::env::var("SWAYSOCK").is_ok() {
        return "sway".to_string();
    }
    if std::env::var("RIVER_SOCKET").is_ok() {
        return "river".to_string();
    }
    if std::env::var("WAYFIRE_CONFIG_FILE").is_ok() {
        return "wayfire".to_string();
    }

    if let Ok(val) = std::env::var("XDG_CURRENT_DESKTOP") {
        let clean = val.trim();
        if !clean.is_empty() {
            let primary = clean.split(':').next_back().unwrap_or(clean).trim();
            if !primary.is_empty() && !primary.eq_ignore_ascii_case("x-generic") {
                return format_wm_name(primary);
            }
        }
    }

    if let Ok(val) = std::env::var("DESKTOP_SESSION") {
        let clean = val.trim();
        if !clean.is_empty() && !clean.eq_ignore_ascii_case("default") {
            let base = clean.split('/').next_back().unwrap_or(clean);
            return format_wm_name(base);
        }
    }

    if let Ok(val) = std::env::var("WINDOWMANAGER") {
        let clean = val.trim();
        if !clean.is_empty() {
            let base = clean.split('/').next_back().unwrap_or(clean);
            return format_wm_name(base);
        }
    }

    if let Some(wm) = find_wm_from_proc() {
        return format_wm_name(&wm);
    }

    "unknown".to_string()
}

fn format_wm_name(raw: &str) -> String {
    match raw.to_lowercase().as_str() {
        "kde" | "plasma" => "KDE Plasma".to_string(),
        "gnome" => "GNOME".to_string(),
        "xfce" | "xfce4" => "XFCE".to_string(),
        "mate" => "MATE".to_string(),
        "cinnamon" => "Cinnamon".to_string(),
        "lxqt" => "LXQt".to_string(),
        "cosmic" => "COSMIC".to_string(),
        "hyprland" => "Hyprland".to_string(),
        "niri" => "niri".to_string(),
        "sway" => "sway".to_string(),
        "river" => "river".to_string(),
        "wayfire" => "wayfire".to_string(),
        "i3" => "i3".to_string(),
        "bspwm" => "bspwm".to_string(),
        "dwm" => "dwm".to_string(),
        "awesome" => "awesome".to_string(),
        "xmonad" => "xmonad".to_string(),
        "openbox" => "Openbox".to_string(),
        "qtile" => "qtile".to_string(),
        _ => raw.to_string(),
    }
}

fn find_wm_from_proc() -> Option<String> {
    let known_wms = [
        "niri",
        "hyprland",
        "sway",
        "river",
        "wayfire",
        "labwc",
        "weston",
        "i3",
        "bspwm",
        "dwm",
        "awesome",
        "xmonad",
        "openbox",
        "qtile",
        "fluxbox",
        "herbstluftwm",
        "spectrwm",
        "compiz",
        "mutter",
        "kwin_wayland",
        "kwin_x11",
        "kwin",
        "enlightenment",
        "pekwm",
        "icewm",
    ];

    let proc_dir = fs::read_dir("/proc").ok()?;
    for entry in proc_dir.filter_map(|e| e.ok()) {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if !name_str.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let comm_path = entry.path().join("comm");
        if let Ok(comm) = fs::read_to_string(comm_path) {
            let comm = comm.trim();
            for &wm in &known_wms {
                if comm.eq_ignore_ascii_case(wm) {
                    return Some(wm.to_string());
                }
            }
        }
    }
    None
}

fn parse_ppid_from_stat(stat: &str) -> Option<u32> {
    let (_, after_comm) = stat.rsplit_once(')')?;
    after_comm.split_whitespace().nth(1)?.parse::<u32>().ok()
}

fn get_shell() -> String {
    if let Ok(val) = std::env::var("SHELL") {
        let clean = val.trim();
        if !clean.is_empty() {
            let name = clean.split('/').next_back().unwrap_or(clean);
            return name.to_string();
        }
    }

    if let Ok(stat) = fs::read_to_string("/proc/self/stat")
        && let Some(ppid) = parse_ppid_from_stat(&stat)
        && let Ok(comm) = fs::read_to_string(format!("/proc/{}/comm", ppid))
    {
        let clean = comm.trim();
        if !clean.is_empty() {
            return clean.to_string();
        }
    }

    "unknown".to_string()
}

fn get_terminal() -> String {
    if let Ok(val) = std::env::var("TERM_PROGRAM") {
        let clean = val.trim();
        if !clean.is_empty() {
            return clean.to_string();
        }
    }
    if std::env::var("KITTY_WINDOW_ID").is_ok() {
        return "kitty".to_string();
    }
    if std::env::var("ALACRITTY_SOCKET").is_ok() {
        return "Alacritty".to_string();
    }
    if std::env::var("GHOSTTY_RESOURCES_DIR").is_ok() {
        return "Ghostty".to_string();
    }
    if std::env::var("WEZTERM_EXECUTABLE").is_ok() {
        return "WezTerm".to_string();
    }
    if std::env::var("KONSOLE_VERSION").is_ok() {
        return "Konsole".to_string();
    }
    if std::env::var("GNOME_TERMINAL_SCREEN").is_ok() {
        return "GNOME Terminal".to_string();
    }
    if std::env::var("WT_SESSION").is_ok() {
        return "Windows Terminal".to_string();
    }

    // Walk up the parent chain in /proc skipping shells and multiplexers
    const SKIP: &[&str] = &[
        "sh",
        "bash",
        "zsh",
        "fish",
        "dash",
        "nu",
        "elvish",
        "tmux",
        "screen",
        "tmux: server",
        "cardfetch",
        "sudo",
        "login",
    ];
    let mut pid = fs::read_to_string("/proc/self/stat")
        .ok()
        .and_then(|s| parse_ppid_from_stat(&s));
    for _ in 0..8 {
        let Some(cur) = pid else { break };
        if cur <= 1 {
            break;
        }
        if let Ok(comm) = fs::read_to_string(format!("/proc/{}/comm", cur)) {
            let name = comm.trim();
            if !name.is_empty() && !SKIP.iter().any(|&s| name.eq_ignore_ascii_case(s)) {
                return name.to_string();
            }
        }
        pid = fs::read_to_string(format!("/proc/{}/stat", cur))
            .ok()
            .and_then(|s| parse_ppid_from_stat(&s));
    }

    if let Ok(term) = std::env::var("TERM") {
        let clean = term.trim();
        if !clean.is_empty() {
            return clean.to_string();
        }
    }

    "unknown".to_string()
}

fn parse_cpuinfo(content: &str) -> Option<String> {
    let mut model: Option<String> = None;
    let mut threads: usize = 0;

    for line in content.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            if key == "processor" {
                threads += 1;
            } else if key == "model name" && model.is_none() {
                let raw = v.trim();
                let cleaned = raw
                    .replace("(R)", "")
                    .replace("(TM)", "")
                    .replace("(tm)", "")
                    .replace("(r)", "");
                let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
                if !collapsed.is_empty() {
                    model = Some(collapsed);
                }
            }
        }
    }

    let model_name = model?;
    if threads > 0 {
        Some(format!("{} ({})", model_name, threads))
    } else {
        Some(model_name)
    }
}

fn get_cpu() -> String {
    fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|c| parse_cpuinfo(&c))
        .unwrap_or_else(|| "unknown".to_string())
}

fn parse_meminfo(content: &str) -> Option<UsageInfo> {
    let mut mem_total_kb: Option<u64> = None;
    let mut mem_avail_kb: Option<u64> = None;
    let mut mem_free_kb: Option<u64> = None;
    let mut buffers_kb: Option<u64> = None;
    let mut cached_kb: Option<u64> = None;
    let mut sreclaimable_kb: Option<u64> = None;
    let mut shmem_kb: Option<u64> = None;

    for line in content.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let k = k.trim();
            let v_num = v
                .split_whitespace()
                .next()
                .and_then(|n| n.parse::<u64>().ok());
            match k {
                "MemTotal" => mem_total_kb = v_num,
                "MemAvailable" => mem_avail_kb = v_num,
                "MemFree" => mem_free_kb = v_num,
                "Buffers" => buffers_kb = v_num,
                "Cached" => cached_kb = v_num,
                "SReclaimable" => sreclaimable_kb = v_num,
                "Shmem" => shmem_kb = v_num,
                _ => {}
            }
        }
    }

    let total_kb = mem_total_kb.filter(|&t| t > 0)?;
    let avail_kb = mem_avail_kb.unwrap_or_else(|| {
        let free = mem_free_kb.unwrap_or(0);
        let buffers = buffers_kb.unwrap_or(0);
        let cached = cached_kb.unwrap_or(0);
        let srec = sreclaimable_kb.unwrap_or(0);
        let shmem = shmem_kb.unwrap_or(0);
        free + buffers + cached + srec.saturating_sub(shmem)
    });

    let used_kb = total_kb.saturating_sub(avail_kb);
    let total_gib = total_kb as f64 / 1_048_576.0;
    let used_gib = used_kb as f64 / 1_048_576.0;
    let pct = (used_kb as f64 / total_kb as f64) * 100.0;

    Some(UsageInfo {
        used_gib,
        total_gib,
        pct,
    })
}

fn get_memory() -> Option<UsageInfo> {
    fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|c| parse_meminfo(&c))
}

fn get_disk(mount_path: &str) -> Option<UsageInfo> {
    let path = CString::new(mount_path).ok()?;
    let mut stat = MaybeUninit::<libc::statvfs>::uninit();
    let res = unsafe { libc::statvfs(path.as_ptr(), stat.as_mut_ptr()) };
    if res != 0 {
        return None;
    }

    let stat = unsafe { stat.assume_init() };
    let frsize = if stat.f_frsize > 0 {
        stat.f_frsize
    } else {
        stat.f_bsize
    };
    let total_bytes = stat.f_blocks.saturating_mul(frsize);
    let free_bytes = stat.f_bfree.saturating_mul(frsize);

    if total_bytes == 0 {
        return None;
    }

    let used_bytes = total_bytes.saturating_sub(free_bytes);
    let total_gib = total_bytes as f64 / 1_073_741_824.0;
    let used_gib = used_bytes as f64 / 1_073_741_824.0;
    let pct = (used_bytes as f64 / total_bytes as f64) * 100.0;

    Some(UsageInfo {
        used_gib,
        total_gib,
        pct,
    })
}

fn get_battery() -> Option<String> {
    let dir = fs::read_dir("/sys/class/power_supply").ok()?;
    let mut names: Vec<String> = dir
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.starts_with("BAT").then_some(name)
        })
        .collect();
    names.sort();

    for name in names {
        let base = Path::new("/sys/class/power_supply").join(&name);
        if let Ok(cap) = fs::read_to_string(base.join("capacity")) {
            let cap = cap.trim();
            if cap.is_empty() {
                continue;
            }
            let status = fs::read_to_string(base.join("status"))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            return Some(match status {
                Some(st) => format!("{}% ({})", cap, st),
                None => format!("{}%", cap),
            });
        }
    }
    None
}

fn get_local_ip() -> String {
    let mut ifap: *mut libc::ifaddrs = ptr::null_mut();
    if unsafe { libc::getifaddrs(&mut ifap) } != 0 || ifap.is_null() {
        return "unknown".to_string();
    }

    let mut result = None;
    let mut cur = ifap;
    while !cur.is_null() {
        let ifa = unsafe { &*cur };
        let flags = ifa.ifa_flags as i32;
        let is_up = (flags & libc::IFF_UP) != 0;
        let is_loopback = (flags & libc::IFF_LOOPBACK) != 0;
        if is_up && !is_loopback && !ifa.ifa_addr.is_null() {
            let family = unsafe { (*ifa.ifa_addr).sa_family } as i32;
            if family == libc::AF_INET {
                let sin = unsafe { &*(ifa.ifa_addr as *const libc::sockaddr_in) };
                let ip = Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr));
                result = Some(ip.to_string());
                break;
            }
        }
        cur = ifa.ifa_next;
    }

    unsafe { libc::freeifaddrs(ifap) };
    result.unwrap_or_else(|| "unknown".to_string())
}

fn parse_loadavg(content: &str) -> Option<String> {
    let mut it = content.split_whitespace();
    let l1 = it.next()?;
    let l5 = it.next()?;
    let l15 = it.next()?;
    Some(format!("{}, {}, {}", l1, l5, l15))
}

fn get_load() -> String {
    fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|c| parse_loadavg(&c))
        .unwrap_or_else(|| "unknown".to_string())
}

fn parse_dpkg_status(content: &[u8]) -> usize {
    const NEEDLE: &[u8] = b"\nStatus: install ok installed";
    content
        .windows(NEEDLE.len())
        .filter(|w| *w == NEEDLE)
        .count()
        + usize::from(content.starts_with(b"Status: install ok installed"))
}

fn parse_xbps_plist(content: &[u8]) -> usize {
    const NEEDLE: &[u8] = b"<string>installed</string>";
    content
        .windows(NEEDLE.len())
        .filter(|w| *w == NEEDLE)
        .count()
}

fn parse_pacman_db_path(content: &str) -> Option<String> {
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=')
            && k.trim() == "DBPath"
        {
            let path = v.trim().trim_end_matches('/');
            if !path.is_empty() {
                return Some(path.to_string());
            }
        }
    }
    None
}

fn count_pacman_packages() -> usize {
    let db_path = fs::read_to_string("/etc/pacman.conf")
        .ok()
        .and_then(|c| parse_pacman_db_path(&c))
        .unwrap_or_else(|| "/var/lib/pacman".to_string());
    let local_dir = Path::new(&db_path).join("local");
    fs::read_dir(local_dir)
        .ok()
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| {
                    e.file_type().map(|t| t.is_dir()).unwrap_or(false)
                        && !e.file_name().to_string_lossy().starts_with('.')
                })
                .count()
        })
        .unwrap_or(0)
}

fn is_flatpak_hidden_extension(id: &str) -> bool {
    id.ends_with(".Locale")
        || id.ends_with(".Debug")
        || id.ends_with(".Sources")
        || id.ends_with(".Docs")
}

fn count_flatpak_kind(dir: &Path, skip_extensions: bool) -> usize {
    let Ok(ids) = fs::read_dir(dir) else {
        return 0;
    };
    let mut count = 0;
    for id_entry in ids.filter_map(|e| e.ok()) {
        if !id_entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            continue;
        }
        if skip_extensions && is_flatpak_hidden_extension(&id_entry.file_name().to_string_lossy()) {
            continue;
        }
        let Ok(arches) = fs::read_dir(id_entry.path()) else {
            continue;
        };
        for arch_entry in arches.filter_map(|e| e.ok()) {
            // Only real directories (automatically skips the `current` symlink)
            if !arch_entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let Ok(branches) = fs::read_dir(arch_entry.path()) else {
                continue;
            };
            for branch_entry in branches.filter_map(|e| e.ok()) {
                if !branch_entry
                    .file_type()
                    .map(|t| t.is_dir())
                    .unwrap_or(false)
                {
                    continue;
                }
                if branch_entry.path().join("active").exists() {
                    count += 1;
                }
            }
        }
    }
    count
}

fn count_flatpak_root(root: &Path) -> usize {
    count_flatpak_kind(&root.join("app"), false) + count_flatpak_kind(&root.join("runtime"), true)
}

fn count_dirs(path: &Path) -> usize {
    fs::read_dir(path)
        .ok()
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
                .count()
        })
        .unwrap_or(0)
}

fn get_packages() -> String {
    let mut parts = Vec::new();

    // 1. Pacman
    let pacman = count_pacman_packages();
    if pacman > 0 {
        parts.push(format!("{} (pacman)", pacman));
    }

    // 2. Dpkg (only actually installed packages)
    if let Ok(content) = fs::read("/var/lib/dpkg/status") {
        let count = parse_dpkg_status(&content);
        if count > 0 {
            parts.push(format!("{} (dpkg)", count));
        }
    }

    // 3. RPM (Fedora, RHEL, openSUSE, etc.)
    if (Path::new("/var/lib/rpm").is_dir() || Path::new("/usr/lib/sysimage/rpm").is_dir())
        && let Ok(output) = Command::new("rpm")
            .args(["-qa", "--nodigest", "--nosignature"])
            .output()
        && output.status.success()
    {
        let count = output.stdout.iter().filter(|&&b| b == b'\n').count();
        if count > 0 {
            parts.push(format!("{} (rpm)", count));
        }
    }

    // 4. Flatpak (active app + runtime branches, excluding hidden extensions)
    let mut flatpak_count = count_flatpak_root(Path::new("/var/lib/flatpak"));
    let user_flatpak_root = std::env::var("XDG_DATA_HOME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(|xdg| Path::new(&xdg).join("flatpak"))
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|home| Path::new(&home).join(".local/share/flatpak"))
        });
    if let Some(ref root) = user_flatpak_root {
        flatpak_count += count_flatpak_root(root);
    }
    if flatpak_count > 0 {
        parts.push(format!("{} (flatpak)", flatpak_count));
    }

    // 5. Snap (deduplicate revisions by package prefix before '_')
    if let Ok(entries) = fs::read_dir("/var/lib/snapd/snaps") {
        let mut unique = HashSet::new();
        for entry in entries.filter_map(|e| e.ok()) {
            let file_name = entry.file_name();
            let name = file_name.to_string_lossy();
            if let Some(stem) = name.strip_suffix(".snap") {
                let pkg = stem.split('_').next().unwrap_or(stem);
                unique.insert(pkg.to_string());
            }
        }
        if !unique.is_empty() {
            parts.push(format!("{} (snap)", unique.len()));
        }
    }

    // 6. Alpine APK
    if let Ok(content) = fs::read("/lib/apk/db/installed") {
        let count = content.windows(3).filter(|w| *w == b"\nP:").count()
            + usize::from(content.starts_with(b"P:"));
        if count > 0 {
            parts.push(format!("{} (apk)", count));
        }
    }

    // 7. Gentoo Portage
    if let Ok(categories) = fs::read_dir("/var/db/pkg") {
        let mut count = 0;
        for cat in categories.filter_map(|e| e.ok()) {
            if cat.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                count += count_dirs(&cat.path());
            }
        }
        if count > 0 {
            parts.push(format!("{} (portage)", count));
        }
    }

    // 8. Linuxbrew
    let brew = count_dirs(Path::new("/home/linuxbrew/.linuxbrew/Cellar"));
    if brew > 0 {
        parts.push(format!("{} (brew)", brew));
    }

    // 9. Nix (system + user profile)
    let mut nix_count = 0;
    if let Ok(entries) = fs::read_dir("/run/current-system/sw/bin") {
        nix_count += entries.filter_map(|e| e.ok()).count();
    }
    if let Ok(home) = std::env::var("HOME")
        && let Ok(entries) = fs::read_dir(Path::new(&home).join(".nix-profile/bin"))
    {
        nix_count += entries.filter_map(|e| e.ok()).count();
    }
    if nix_count > 0 {
        parts.push(format!("{} (nix)", nix_count));
    }

    // 10. XBPS (Void Linux)
    if let Ok(entries) = fs::read_dir("/var/db/xbps") {
        let mut count = 0;
        for entry in entries.filter_map(|e| e.ok()) {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if name_str.starts_with("pkgdb")
                && name_str.ends_with(".plist")
                && let Ok(content) = fs::read(entry.path())
            {
                count += parse_xbps_plist(&content);
            }
        }
        if count > 0 {
            parts.push(format!("{} (xbps)", count));
        }
    }

    if parts.is_empty() {
        "unknown".to_string()
    } else {
        parts.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_os_release_basic() {
        let sample = r#"
# comment
NAME="EndeavourOS"
PRETTY_NAME="EndeavourOS Linux"
ID=endeavouros
ID_LIKE='arch'
"#;
        let (pretty, name, id, like) = parse_os_release(sample);
        assert_eq!(pretty.as_deref(), Some("EndeavourOS Linux"));
        assert_eq!(name.as_deref(), Some("EndeavourOS"));
        assert_eq!(id, "endeavouros");
        assert_eq!(like, "arch");
    }

    #[test]
    fn match_distro_icon_priority() {
        // ID takes precedence over ID_LIKE
        let (icon_e, color_e) = match_distro_icon("endeavouros", "arch");
        assert_eq!((icon_e, color_e), ("", 5));

        let (icon_m, color_m) = match_distro_icon("linuxmint", "ubuntu debian");
        assert_eq!((icon_m, color_m), ("󰣭", 2));

        // Unknown ID falls back to ID_LIKE
        let (icon_u, color_u) = match_distro_icon("mycustom", "debian");
        assert_eq!((icon_u, color_u), ("󰣚", 1));
    }

    #[test]
    fn parse_uptime_variants() {
        assert_eq!(parse_uptime("45.2 90.0").as_deref(), Some("45s"));
        assert_eq!(parse_uptime("180.0 0.0").as_deref(), Some("3m"));
        assert_eq!(parse_uptime("7500.0 0.0").as_deref(), Some("2h 5m"));
        assert_eq!(parse_uptime("90061.0 0.0").as_deref(), Some("1d 1h 1m"));
        assert_eq!(parse_uptime(""), None);
    }

    #[test]
    fn parse_meminfo_values() {
        let sample = "\
MemTotal:       16384000 kB
MemFree:         2000000 kB
MemAvailable:    8192000 kB
";
        let mem = parse_meminfo(sample).unwrap();
        assert!((mem.pct - 50.0).abs() < 0.01);
        assert!((mem.total_gib - 15.625).abs() < 0.01);
    }

    #[test]
    fn parse_dpkg_status_ignores_deinstalled() {
        let sample = b"\
Package: bash
Status: install ok installed

Package: oldpkg
Status: deinstall ok config-files

Package: coreutils
Status: install ok installed
";
        assert_eq!(parse_dpkg_status(sample), 2);
    }

    #[test]
    fn parse_xbps_plist_counts_installed() {
        let sample = b"<dict><key>state</key><string>installed</string><key>state</key><string>unpacked</string><key>state</key><string>installed</string></dict>";
        assert_eq!(parse_xbps_plist(sample), 2);
    }

    #[test]
    fn parse_ppid_handles_spaces_in_comm() {
        let stat = "1234 (my weird proc) S 5678 1234 1234 0 -1 4194304";
        assert_eq!(parse_ppid_from_stat(stat), Some(5678));
    }

    #[test]
    fn parse_cpuinfo_cleans_model_and_counts_threads() {
        let sample = "\
processor\t: 0
model name\t: Intel(R) Core(TM) i7-12700H CPU @ 2.30GHz

processor\t: 1
model name\t: Intel(R) Core(TM) i7-12700H CPU @ 2.30GHz
";
        assert_eq!(
            parse_cpuinfo(sample).as_deref(),
            Some("Intel Core i7-12700H CPU @ 2.30GHz (2)")
        );
    }

    #[test]
    fn parse_loadavg_formats_three_values() {
        assert_eq!(
            parse_loadavg("0.42 0.35 0.28 1/512 9876").as_deref(),
            Some("0.42, 0.35, 0.28")
        );
    }

    #[test]
    fn parse_pacman_db_path_works() {
        assert_eq!(
            parse_pacman_db_path("#DBPath = /custom/pacman/\nRootDir = /\n"),
            None
        );
        assert_eq!(
            parse_pacman_db_path("DBPath = /custom/pacman/\n").as_deref(),
            Some("/custom/pacman")
        );
    }

    #[test]
    fn count_flatpak_root_matches_active_branches_and_skips_locale() {
        let base =
            std::env::temp_dir().join(format!("cardfetch-flatpak-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);

        // 1 active app
        let app_branch = base.join("app/org.example.App/x86_64/stable");
        fs::create_dir_all(&app_branch).unwrap();
        fs::write(app_branch.join("active"), b"").unwrap();
        // `current` dir/symlink must not double-count
        let _ =
            std::os::unix::fs::symlink("x86_64/stable", base.join("app/org.example.App/current"));

        // 2 active runtime branches
        for b in ["25.08", "26.08"] {
            let rt_branch = base
                .join("runtime/org.freedesktop.Platform.GL.default/x86_64")
                .join(b);
            fs::create_dir_all(&rt_branch).unwrap();
            fs::write(rt_branch.join("active"), b"").unwrap();
        }

        // Hidden extension (.Locale) must be skipped
        let loc_branch = base.join("runtime/org.gnome.Platform.Locale/x86_64/51");
        fs::create_dir_all(&loc_branch).unwrap();
        fs::write(loc_branch.join("active"), b"").unwrap();

        // Branch without `active` must be skipped
        let inactive_branch = base.join("runtime/org.example.Inactive/x86_64/1.0");
        fs::create_dir_all(&inactive_branch).unwrap();

        assert_eq!(count_flatpak_root(&base), 3);
        let _ = fs::remove_dir_all(&base);
    }
}
