use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use image::imageops::FilterType;
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, Borders, Cell, Clear, Gauge, List, ListItem, ListState, Paragraph, Row, Table, Wrap,
    },
    Frame, Terminal,
};
use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::io;
use std::time::Duration;
use sysinfo::{Disks, System};
use wmi::{COMLibrary, WMIConnection};

struct HardwareDatabase {
    gpus: HashMap<&'static str, u32>,
    cpus: HashMap<&'static str, u32>,
}

fn load_hardware_db() -> HardwareDatabase {
    let gpus = HashMap::from([
        // Legacy & Integrated Graphics
        ("hd 2000", 250),
        ("hd 3000", 350),
        ("hd 4000", 450),
        ("hd 4400", 550),
        ("hd 4600", 650),
        ("hd graphics", 600),
        ("hd 520", 850),
        ("hd 530", 950),
        ("hd 620", 1050),
        ("hd 630", 1150),
        ("uhd graphics", 1000),
        ("uhd 620", 1100),
        ("uhd 630", 1250),
        ("uhd 730", 1550),
        ("uhd 770", 2100),
        ("iris xe", 2700),
        ("arc graphics", 4800),
        ("arc a380", 7400),
        ("arc a580", 13200),
        ("arc a750", 14800),
        ("arc a770", 16200),
        ("arc b570", 17800),
        ("arc b580", 20600),
        ("vega 3", 1200),
        ("vega 7", 1950),
        ("vega 8", 2100),
        ("660m", 3400),
        ("680m", 4200),
        ("760m", 4600),
        ("780m", 5600),
        ("880m", 6300),
        ("890m", 7100),
        // NVIDIA GT / GTX (Desktop & Laptop)
        ("gt 610", 350),
        ("610", 350),
        ("gt 630", 500),
        ("630", 500),
        ("gt 640", 750),
        ("640", 750),
        ("gt 710", 650),
        ("gt 720", 800),
        ("720", 800),
        ("gt 730", 950),
        ("gt 740", 1200),
        ("740", 1200),
        ("gt 1030", 2300),
        ("gtx 560", 2400),
        ("gtx 650", 1800),
        ("gtx 660", 3400),
        ("gtx 670", 4500),
        ("gtx 680", 5100),
        ("gtx 750", 3200),
        ("gtx 750 ti", 3600),
        ("gtx 760", 4400),
        ("gtx 770", 5600),
        ("gtx 780", 7200),
        ("gtx 950", 4800),
        ("gtx 960", 5900),
        ("gtx 970", 8600),
        ("gtx 980", 10400),
        ("gtx 1050", 4700),
        ("gtx 1050 laptop", 4200),
        ("gtx 1050 ti", 6200),
        ("gtx 1050 ti laptop", 5600),
        ("gtx 1060", 9500),
        ("gtx 1060 laptop", 8400),
        ("gtx 1070", 13400),
        ("gtx 1070 laptop", 11800),
        ("gtx 1080", 15200),
        ("gtx 1080 ti", 18400),
        ("gtx 1630", 4900),
        ("gtx 1650", 7800),
        ("gtx 1650 laptop", 6900),
        ("gtx 1650 ti", 7600),
        ("gtx 1650 ti laptop", 7600),
        ("gtx 1660", 11400),
        ("gtx 1660 super", 12600),
        ("gtx 1660 ti", 12800),
        ("gtx 1660 ti laptop", 10900),
        // NVIDIA RTX (Desktop & Laptop)
        ("rtx 2050", 9200),
        ("rtx 2050 laptop", 9200),
        ("rtx 2060", 13900),
        ("rtx 2060 laptop", 11500),
        ("rtx 2070", 16100),
        ("rtx 2070 laptop", 13600),
        ("rtx 2080", 18500),
        ("rtx 3050", 12700),
        ("rtx 3050 laptop", 10400),
        ("rtx 3060", 16900),
        ("rtx 3060 laptop", 14600),
        ("rtx 3060 ti", 20300),
        ("rtx 3070", 22200),
        ("rtx 3070 laptop", 18100),
        ("rtx 3080", 25100),
        ("rtx 3080 laptop", 20400),
        ("rtx 4050", 14800),
        ("rtx 4050 laptop", 14800),
        ("rtx 4060", 19600),
        ("rtx 4060 laptop", 17400),
        ("rtx 4070", 26900),
        ("rtx 4070 laptop", 21200),
        ("rtx 4080", 34500),
        ("rtx 4080 laptop", 27900),
        ("rtx 4090", 38800),
        ("rtx 4090 laptop", 31500),
        ("rtx 5050", 18200),
        ("rtx 5050 laptop", 16800),
        ("rtx 5060", 23500),
        ("rtx 5060 laptop", 20800),
        ("rtx 5070", 31200),
        ("rtx 5070 laptop", 25400),
        ("rtx 5070 ti", 36400),
        ("rtx 5080", 41500),
        ("rtx 5080 laptop", 33200),
        ("rtx 5090", 51000),
        // AMD Radeon
        ("rx 460", 4100),
        ("rx 470", 7200),
        ("rx 480", 8100),
        ("rx 560", 4300),
        ("rx 570", 7900),
        ("rx 580", 8800),
        ("rx 590", 9600),
        ("rx 5500 xt", 9400),
        ("rx 5600 xt", 13200),
        ("rx 5700 xt", 16400),
        ("rx 6500 xt", 9800),
        ("rx 6600", 15100),
        ("rx 6600m", 13900),
        ("rx 6600 xt", 17500),
        ("rx 6700 xt", 20100),
        ("rx 6800 xt", 24800),
        ("rx 7600", 17600),
        ("rx 7600s", 15200),
        ("rx 7700s", 17400),
        ("rx 7700 xt", 22800),
        ("rx 7800 xt", 26100),
        ("rx 7900 xt", 31500),
        ("rx 7900 xtx", 35800),
        ("rx 9060 xt", 22900),
        ("rx 9070", 29800),
        ("rx 9070 xt", 34900),
    ]);

    let cpus = HashMap::from([
        // Generic Tier Fallbacks (when developers omit model numbers)
        ("i3", 4500),
        ("i5", 9500),
        ("i7", 14000),
        ("i9", 22000),
        ("ryzen 3", 8500),
        ("ryzen 5", 15000),
        ("ryzen 7", 21000),
        ("ryzen 9", 28000),
        // Specific Models
        ("core 2 duo", 1200),
        ("core 2 quad", 2100),
        ("dual core", 1500),
        ("dual-core", 1500),
        ("quad core", 3000),
        ("quad-core", 3000),
        ("i3-4130", 3600),
        ("i5-4460", 5100),
        ("i7-4770", 6900),
        ("i7-4790k", 8100),
        ("i3-6100", 4400),
        ("i5-6400", 5500),
        ("i5-6600k", 6600),
        ("i7-6700", 8100),
        ("i3-7100", 4700),
        ("i5-7400", 5800),
        ("i7-7700", 8600),
        ("i3-8100", 6300),
        ("i5-8400", 9400),
        ("i7-8700", 12600),
        ("i5-9400f", 9800),
        ("i5-9600k", 11100),
        ("i7-9700k", 14200),
        ("i7-9750h", 11200),
        ("i5-10300h", 8900),
        ("i5-10400", 12400),
        ("i5-10600", 13800),
        ("i5-10600k", 14500),
        ("i7-10750h", 12400),
        ("i7-10700", 16200),
        ("i7-10700k", 18100),
        ("i5-11400h", 15400),
        ("i5-11400", 16800),
        ("i5-11600k", 19100),
        ("i7-11700k", 20600),
        ("i7-11800h", 19800),
        ("i5-12400", 19500),
        ("i5-12450h", 17900),
        ("i5-12500h", 20400),
        ("i7-12700h", 23800),
        ("i7-12700k", 25600),
        ("i5-13400", 23200),
        ("i5-13420h", 20800),
        ("i5-13500h", 23100),
        ("i7-13620h", 24200),
        ("i7-13700h", 26400),
        ("i5-14400", 24500),
        ("i7-14650hx", 28100),
        ("i7-14700h", 28600),
        ("i7-14700k", 31800),
        ("ultra 5 125h", 21400),
        ("ultra 7 155h", 24600),
        ("ultra 9 185h", 26900),
        ("ultra 5 225h", 24900),
        ("ultra 7 255h", 28800),
        ("ultra 7 265k", 33400),
        ("ultra 9 285k", 38500),
        ("fx-6300", 4100),
        ("fx-8350", 5600),
        ("ryzen 3 1200", 6300),
        ("ryzen 5 1400", 7700),
        ("ryzen 5 1600", 11800),
        ("ryzen 7 1700", 13600),
        ("ryzen 3 3100", 11600),
        ("ryzen 3 3300x", 12900),
        ("ryzen 5 2600", 12800),
        ("ryzen 5 3600", 17400),
        ("ryzen 5 3600x", 17900),
        ("ryzen 7 3700x", 21200),
        ("ryzen 5 4600h", 14200),
        ("ryzen 7 4800h", 17800),
        ("ryzen 5 5500", 18600),
        ("ryzen 5 5600", 21400),
        ("ryzen 5 5600x", 21800),
        ("ryzen 5 5600h", 16900),
        ("ryzen 7 5700x", 24800),
        ("ryzen 7 5800h", 20400),
        ("ryzen 7 5800x3d", 28900),
        ("ryzen 5 7535hs", 18200),
        ("ryzen 5 7600", 26800),
        ("ryzen 7 7735hs", 22900),
        ("ryzen 7 7840hs", 25800),
        ("ryzen 7 7800x3d", 34300),
        ("ryzen 5 8600g", 23100),
        ("ryzen 7 8700g", 26400),
        ("ryzen 7 8845hs", 26200),
        ("ryzen ai 7 350", 26800),
        ("ryzen ai 9 365", 29400),
        ("ryzen ai 9 hx 370", 31900),
        ("ryzen 5 9600x", 29500),
        ("ryzen 7 9700x", 32800),
        ("ryzen 7 9800x3d", 39500),
    ]);

    HardwareDatabase { gpus, cpus }
}

#[derive(Deserialize, Debug)]
#[serde(rename = "Win32_VideoController")]
struct VideoController {
    #[serde(rename = "Name")]
    name: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
struct SteamSearchResult {
    appid: String,
    name: String,
}

#[derive(Deserialize, Debug)]
struct StoreSearchResponse {
    items: Vec<StoreSearchItem>,
}

#[derive(Deserialize, Debug)]
struct StoreSearchItem {
    id: u64,
    name: String,
}

#[derive(Deserialize, Debug, Clone)]
struct SteamAppResponse {
    success: bool,
    data: Option<SteamAppData>,
}

#[derive(Deserialize, Debug, Clone)]
struct SteamAppData {
    name: String,
    header_image: Option<String>,
    pc_requirements: Option<PcRequirements>,
    categories: Option<Vec<SteamCategory>>,
}

#[derive(Deserialize, Debug, Clone)]
struct SteamCategory {
    description: String,
}

#[derive(Deserialize, Debug, Clone)]
struct PcRequirements {
    minimum: Option<String>,
    recommended: Option<String>,
}

struct SystemSpecs {
    cpu_name: String,
    cpu_score: Option<u32>,
    total_ram_gb: f64,
    gpu_name: String,
    gpu_score: Option<u32>,
    disks_free: Vec<(String, f64)>,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum CheckStatus {
    Pass,
    Close,
    Fail,
    Info,
}

impl CheckStatus {
    fn label(&self) -> &'static str {
        match self {
            CheckStatus::Pass => "PASS",
            CheckStatus::Close => "CLOSE",
            CheckStatus::Fail => "FAIL",
            CheckStatus::Info => "INFO",
        }
    }

    fn color(&self) -> Color {
        match self {
            CheckStatus::Pass => Color::Green,
            CheckStatus::Close => Color::Yellow,
            CheckStatus::Fail => Color::Red,
            CheckStatus::Info => Color::Cyan,
        }
    }
}

#[derive(Clone)]
struct ComponentEval {
    status: CheckStatus,
    detail: String,
    ratio_pct: Option<u16>,
}

#[derive(Clone)]
struct TierReport {
    cpu: ComponentEval,
    gpu: ComponentEval,
    ram: ComponentEval,
    storage: ComponentEval,
}

struct GameEvaluation {
    game_name: String,
    minimum: Option<TierReport>,
    recommended: Option<TierReport>,
    verdict_text: String,
    verdict_color: Color,
    storage_warning: Option<String>,
    vr_notice: Option<String>,
    raw_min_text: String,
    raw_rec_text: String,
    cover_art: Option<Vec<Line<'static>>>,
}

#[derive(PartialEq, Eq)]
enum FocusArea {
    SearchInput,
    ResultsList,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum GaugeTier {
    Minimum,
    Recommended,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum ActiveModal {
    None,
    RawSpecs,
    Methodology,
}

struct AppState {
    specs: SystemSpecs,
    db: HardwareDatabase,
    search_query: String,
    search_selected_all: bool,
    search_results: Vec<SteamSearchResult>,
    list_state: ListState,
    evaluation: Option<GameEvaluation>,
    status_message: String,
    focus: FocusArea,
    gauge_tier: GaugeTier,
    active_modal: ActiveModal,
}

fn truncate_with_ellipsis(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let count = text.chars().count();
    if count <= max_chars {
        text.to_string()
    } else if max_chars <= 3 {
        ".".repeat(max_chars)
    } else {
        let truncated: String = text.chars().take(max_chars - 3).collect();
        format!("{}...", truncated)
    }
}

fn wrap_text_lines(text: &str, max_width: usize) -> Vec<String> {
    if max_width == 0 {
        return vec![text.to_string()];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut current_len = 0;

    for word in text.split_whitespace() {
        let w_len = word.chars().count();
        if current_len == 0 {
            if w_len > max_width {
                let mut chars = word.chars();
                while current_len < w_len {
                    let chunk: String = chars.by_ref().take(max_width).collect();
                    if chunk.is_empty() {
                        break;
                    }
                    let c_len = chunk.chars().count();
                    if c_len == max_width {
                        lines.push(chunk);
                    } else {
                        current = chunk;
                        current_len = c_len;
                    }
                }
            } else {
                current.push_str(word);
                current_len = w_len;
            }
        } else if current_len + 1 + w_len <= max_width {
            current.push(' ');
            current.push_str(word);
            current_len += 1 + w_len;
        } else {
            lines.push(current);
            current = word.to_string();
            current_len = w_len;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn clean_display_text(raw: &str) -> String {
    raw.replace('®', "")
        .replace('™', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_ratio_detail(ratio: u16, target_label: &str) -> String {
    format!("{}% of {}", ratio, target_label)
}

fn fetch_cover_halfblocks(url: &str, width_cols: u32, height_rows: u32) -> Option<Vec<Line<'static>>> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .ok()?;
    let bytes = client.get(url).send().ok()?.bytes().ok()?;
    let img = image::load_from_memory(&bytes).ok()?;
    let resized = img
        .resize_exact(width_cols, height_rows * 2, FilterType::Triangle)
        .to_rgb8();

    let mut lines = Vec::with_capacity(height_rows as usize);
    for row in 0..height_rows {
        let mut spans = Vec::with_capacity(width_cols as usize);
        for col in 0..width_cols {
            let top = resized.get_pixel(col, row * 2);
            let bot = resized.get_pixel(col, row * 2 + 1);
            spans.push(Span::styled(
                "▀",
                Style::default()
                    .fg(Color::Rgb(top[0], top[1], top[2]))
                    .bg(Color::Rgb(bot[0], bot[1], bot[2])),
            ));
        }
        lines.push(Line::from(spans));
    }
    Some(lines)
}

fn detect_hardware(db: &HardwareDatabase) -> SystemSpecs {
    let mut sys = System::new_all();
    sys.refresh_all();

    let cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .unwrap_or_else(|| "Unknown CPU".to_string());

    let total_ram_gb = sys.total_memory() as f64 / 1_073_741_824.0;

    let disks = Disks::new_with_refreshed_list();
    let mut disks_free = Vec::new();
    for disk in &disks {
        let mount = disk.mount_point().to_string_lossy().to_string();
        let free_gb = disk.available_space() as f64 / 1_073_741_824.0;
        if free_gb > 0.1 {
            disks_free.push((mount, free_gb));
        }
    }

    let mut gpu_name = "Unknown GPU".to_string();
    if let Ok(com_con) = COMLibrary::new() {
        if let Ok(wmi_con) = WMIConnection::new(com_con) {
            if let Ok(gpus) = wmi_con.query::<VideoController>() {
                let selected = gpus
                    .iter()
                    .find(|g| {
                        let n = g.name.as_deref().unwrap_or("").to_lowercase();
                        n.contains("nvidia") || n.contains("amd") || n.contains("arc")
                    })
                    .or_else(|| gpus.first());

                if let Some(gpu) = selected {
                    gpu_name = gpu.name.clone().unwrap_or_else(|| "Unknown GPU".to_string());
                }
            }
        }
    }

    let is_laptop_cpu = {
        let lower_cpu = cpu_name.to_lowercase();
        Regex::new(r"\b\d{4,5}(?:h|hx|hs|u|p)\b")
            .unwrap()
            .is_match(&lower_cpu)
    };

    let cpu_score = find_hardware_score(&cpu_name, &db.cpus, false).map(|(_, s)| s);
    let gpu_score = find_hardware_score(&gpu_name, &db.gpus, is_laptop_cpu).map(|(_, s)| s);

    SystemSpecs {
        cpu_name,
        cpu_score,
        total_ram_gb,
        gpu_name,
        gpu_score,
        disks_free,
    }
}

fn normalize_hw_name(raw: &str) -> String {
    let mut s = raw.to_lowercase().replace('®', " ").replace('™', " ");

    let re_rev_hd = Regex::new(r"\b(\d{3,4})\s*hd\b").unwrap();
    s = re_rev_hd.replace_all(&s, "hd $1").to_string();

    let re_parens = Regex::new(r"\([^)]*\)").unwrap();
    s = re_parens.replace_all(&s, " ").to_string();

    let re_ghz = Regex::new(r"@.*|\b\d+(?:[.,]\d+)?\+?\s*ghz\b").unwrap();
    s = re_ghz.replace_all(&s, " ").to_string();

    let re_noise = Regex::new(
        r"\b(cpu|processor|graphics|nvidia|geforce|amd|radeon|intel|core|gpu|or equivalent|or better|or greater|or higher|and above|vram|series|compatible|compliant|32/64bit|32/64-bit|64bit|64-bit)\b",
    )
    .unwrap();
    s = re_noise.replace_all(&s, " ").to_string();

    let re_vram = Regex::new(r"\b\d+\s*gb\b").unwrap();
    s = re_vram.replace_all(&s, " ").to_string();

    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn find_hardware_score(
    raw_name: &str,
    db_map: &HashMap<&'static str, u32>,
    prefer_laptop: bool,
) -> Option<(String, u32)> {
    let normalized = normalize_hw_name(raw_name);
    if normalized.is_empty() {
        return None;
    }

    if prefer_laptop && !normalized.contains("laptop") {
        let laptop_key = format!("{} laptop", normalized);
        if let Some(&score) = db_map.get(laptop_key.as_str()) {
            return Some((laptop_key, score));
        }
    }

    if let Some(&score) = db_map.get(normalized.as_str()) {
        return Some((normalized, score));
    }

    let mut best_match: Option<(String, u32)> = None;
    for (&key, &score) in db_map {
        if (normalized.contains(key) || key.contains(&normalized)) && normalized.len() >= 2 {
            match &best_match {
                None => best_match = Some((key.to_string(), score)),
                Some((prev_key, _)) if key.len() > prev_key.len() => {
                    best_match = Some((key.to_string(), score));
                }
                _ => {}
            }
        }
    }

    if prefer_laptop {
        if let Some((ref matched_k, _)) = best_match {
            if !matched_k.contains("laptop") {
                let laptop_variant = format!("{} laptop", matched_k);
                if let Some(&lap_score) = db_map.get(laptop_variant.as_str()) {
                    return Some((laptop_variant, lap_score));
                }
            }
        }
    }

    best_match
}

fn is_boilerplate_cpu(raw: &str) -> bool {
    let lower = raw.to_lowercase();
    let has_specific_cpu = [
        "i3", "i5", "i7", "i9", "ryzen", "fx-", "ultra", "core 2", "dual core", "dual-core",
        "quad core", "quad-core", "pentium", "celeron", "athlon",
    ]
    .iter()
    .any(|m| lower.contains(m));

    if has_specific_cpu {
        return false;
    }

    lower.contains("64-bit")
        || lower.contains("64 bit")
        || lower.contains("64bit")
        || lower.contains("operating system")
        || lower == "any"
        || lower.contains("sse2")
        || lower == "x86"
        || lower == "x64"
}

fn extract_ghz_only_cpu(raw: &str) -> Option<(String, u32)> {
    let lower = raw.to_lowercase();
    let has_cpu_model = [
        "i3", "i5", "i7", "i9", "ryzen", "fx-", "ultra", "core 2", "pentium", "celeron", "athlon",
    ]
    .iter()
    .any(|m| lower.contains(m));

    if has_cpu_model {
        return None;
    }

    let re_ghz = Regex::new(r"(?i)\b(\d+(?:[.,]\d+)?)\+?\s*ghz\b").unwrap();
    if let Some(cap) = re_ghz.captures(&lower) {
        let num_str = cap[1].replace(',', ".");
        if let Ok(ghz) = num_str.parse::<f64>() {
            let est_score = ((ghz.clamp(1.0, 4.0) * 800.0) as u32).max(1000);
            return Some((format!("{:.1}GHz CPU", ghz), est_score));
        }
    }
    None
}

fn extract_vram_only_score(raw: &str) -> Option<(String, u32)> {
    let lower = raw.to_lowercase();
    let has_gpu_brand = [
        "gtx", "rtx", "rx ", "radeon", "geforce", "arc", "iris", "uhd", "hd", "gt ", "vega",
    ]
    .iter()
    .any(|b| lower.contains(b));

    if has_gpu_brand {
        return None;
    }

    if lower.contains("integrated graphics")
        || lower.contains("onboard graphics")
        || lower.contains("igpu")
    {
        return Some(("Integrated GPU".to_string(), 600));
    }

    let re_mb = Regex::new(r"(?i)\b(\d+)\s*mb\b").unwrap();
    if let Some(cap) = re_mb.captures(&lower) {
        if let Ok(mb) = cap[1].parse::<u32>() {
            let est_score = (mb.clamp(64, 2048) as f64 * 1.2) as u32;
            return Some((format!("{}MB VRAM", mb), est_score.max(400)));
        }
    }

    let re_gb = Regex::new(r"(?i)\b(\d+(?:[.,]\d+)?)\s*gb\b").unwrap();
    if let Some(cap) = re_gb.captures(&lower) {
        let num_str = cap[1].replace(',', ".");
        if let Ok(gb) = num_str.parse::<f64>() {
            let est_score = (gb.clamp(1.0, 8.0) * 1800.0) as u32;
            return Some((format!("{:.0}GB VRAM", gb), est_score));
        }
    }

    if lower.contains("directx")
        || lower.contains("dx9")
        || lower.contains("dx10")
        || lower.contains("dx11")
        || lower.contains("dx12")
        || lower.contains("opengl")
        || lower.contains("shader model")
        || lower.contains("compatible")
        || lower.contains("compliant")
    {
        return Some(("DX/GL GPU".to_string(), 500));
    }

    None
}

fn evaluate_component(
    req_line: &str,
    user_score: Option<u32>,
    db_map: &HashMap<&'static str, u32>,
    is_gpu: bool,
) -> ComponentEval {
    if !is_gpu && is_boilerplate_cpu(req_line) {
        return match user_score {
            Some(u_score) => {
                let ratio = ((u_score as f64 / 1000.0) * 100.0).round() as u16;
                ComponentEval {
                    status: CheckStatus::Pass,
                    detail: format_ratio_detail(ratio, "64-bit req"),
                    ratio_pct: Some(ratio),
                }
            }
            None => ComponentEval {
                status: CheckStatus::Pass,
                detail: "64-bit requirement".to_string(),
                ratio_pct: Some(100),
            },
        };
    }

    if !is_gpu {
        if let Some((ghz_label, est_req_score)) = extract_ghz_only_cpu(req_line) {
            return match user_score {
                Some(u_score) => {
                    let ratio = ((u_score as f64 / est_req_score as f64) * 100.0).round() as u16;
                    let status = if u_score >= est_req_score {
                        CheckStatus::Pass
                    } else {
                        CheckStatus::Close
                    };
                    ComponentEval {
                        status,
                        detail: format_ratio_detail(ratio, &ghz_label),
                        ratio_pct: Some(ratio),
                    }
                }
                None => ComponentEval {
                    status: CheckStatus::Info,
                    detail: ghz_label,
                    ratio_pct: None,
                },
            };
        }
    }

    if is_gpu {
        if let Some((vram_label, est_req_score)) = extract_vram_only_score(req_line) {
            return match user_score {
                Some(u_score) => {
                    let ratio = ((u_score as f64 / est_req_score as f64) * 100.0).round() as u16;
                    let status = if u_score >= est_req_score {
                        CheckStatus::Pass
                    } else if ratio >= 85 {
                        CheckStatus::Close
                    } else {
                        CheckStatus::Fail
                    };
                    ComponentEval {
                        status,
                        detail: format_ratio_detail(ratio, &vram_label),
                        ratio_pct: Some(ratio),
                    }
                }
                None => ComponentEval {
                    status: CheckStatus::Info,
                    detail: vram_label,
                    ratio_pct: None,
                },
            };
        }
    }

    let re_split = Regex::new(r"(?i)\s+(?:or|/|atau|o|oder|ou)\s+").unwrap();
    let candidates: Vec<&str> = re_split.split(req_line).collect();

    let mut matched_candidates: Vec<(String, u32)> = Vec::new();
    for cand in candidates {
        if let Some(m) = find_hardware_score(cand, db_map, false) {
            matched_candidates.push(m);
        }
    }

    matched_candidates.sort_by_key(|(_, score)| *score);
    let selected_req = if matched_candidates.is_empty() {
        None
    } else {
        let idx = (matched_candidates.len() - 1) / 2;
        Some(matched_candidates[idx].clone())
    };

    match (user_score, selected_req) {
        (Some(u_score), Some((req_name, r_score))) => {
            let ratio = ((u_score as f64 / r_score as f64) * 100.0).round() as u16;
            let status = if u_score >= r_score {
                CheckStatus::Pass
            } else if ratio >= 85 {
                CheckStatus::Close
            } else {
                CheckStatus::Fail
            };
            ComponentEval {
                status,
                detail: format_ratio_detail(ratio, &req_name),
                ratio_pct: Some(ratio),
            }
        }
        (None, _) => ComponentEval {
            status: CheckStatus::Info,
            detail: "Local HW not in DB".to_string(),
            ratio_pct: None,
        },
        (_, None) => ComponentEval {
            status: CheckStatus::Info,
            detail: clean_display_text(req_line),
            ratio_pct: None,
        },
    }
}

fn extract_multi_field(req_text: &str, aliases: &[&str]) -> Option<String> {
    for line in req_text.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_lowercase();
        for alias in aliases {
            let prefix_colon = format!("{}:", alias);
            if lower.starts_with(&prefix_colon) {
                let val = trimmed[prefix_colon.len()..].trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
            let prefix_space = format!("{} ", alias);
            if lower.starts_with(&prefix_space) {
                let val = trimmed[prefix_space.len()..].trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

fn extract_multi_capacity_gb(req_text: &str, aliases: &[&str]) -> Option<f64> {
    let joined_aliases = aliases.join("|");
    let pattern_gb = format!(r"(?i)(?:{}):?\s*(\d+(?:[.,]\d+)?)\s*GB", joined_aliases);
    if let Some(cap) = Regex::new(&pattern_gb).unwrap().captures(req_text) {
        return cap
            .get(1)
            .and_then(|m| m.as_str().replace(',', ".").parse::<f64>().ok());
    }
    let pattern_mb = format!(r"(?i)(?:{}):?\s*(\d+(?:[.,]\d+)?)\s*MB", joined_aliases);
    if let Some(cap) = Regex::new(&pattern_mb).unwrap().captures(req_text) {
        return cap
            .get(1)
            .and_then(|m| m.as_str().replace(',', ".").parse::<f64>().ok())
            .map(|mb| mb / 1024.0);
    }
    None
}

fn strip_html(raw: &str) -> String {
    let re = Regex::new(r"<[^>]*>").unwrap();
    let lines: Vec<String> = re
        .replace_all(raw, "\n")
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    let mut merged = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].ends_with(':') && i + 1 < lines.len() && !lines[i + 1].ends_with(':') {
            merged.push(format!("{} {}", lines[i], lines[i + 1]));
            i += 2;
        } else {
            merged.push(lines[i].clone());
            i += 1;
        }
    }
    merged.join("\n")
}

fn build_tier_report(clean_text: &str, specs: &SystemSpecs, db: &HardwareDatabase) -> Option<TierReport> {
    let cpu_req = extract_multi_field(
        clean_text,
        &["processor", "cpu", "procesador", "prozessor", "processeur"],
    );
    let gpu_req = extract_multi_field(
        clean_text,
        &[
            "graphics",
            "gpu",
            "video card",
            "video",
            "gráficos",
            "grafik",
            "carte graphique",
        ],
    );
    let ram_req = extract_multi_capacity_gb(
        clean_text,
        &["memory", "ram", "memoria", "arbeitsspeicher", "mémoire"],
    );
    let storage_req = extract_multi_capacity_gb(
        clean_text,
        &[
            "storage",
            "hard drive",
            "disk space",
            "almacenamiento",
            "speicherplatz",
            "espace disque",
        ],
    );

    if cpu_req.is_none() && gpu_req.is_none() && ram_req.is_none() && storage_req.is_none() {
        return None;
    }

    let cpu = cpu_req
        .map(|req| evaluate_component(&req, specs.cpu_score, &db.cpus, false))
        .unwrap_or(ComponentEval {
            status: CheckStatus::Info,
            detail: "Not listed".to_string(),
            ratio_pct: None,
        });

    let gpu = gpu_req
        .map(|req| evaluate_component(&req, specs.gpu_score, &db.gpus, true))
        .unwrap_or(ComponentEval {
            status: CheckStatus::Info,
            detail: "Not listed".to_string(),
            ratio_pct: None,
        });

    let ram = if let Some(req) = ram_req {
        let ratio = ((specs.total_ram_gb / req) * 100.0).round() as u16;
        let status = if specs.total_ram_gb >= req - 0.5 {
            CheckStatus::Pass
        } else {
            CheckStatus::Fail
        };
        ComponentEval {
            status,
            detail: format!("{:.1} / {:.1} GB ({}%)", specs.total_ram_gb, req, ratio),
            ratio_pct: Some(ratio),
        }
    } else {
        ComponentEval {
            status: CheckStatus::Info,
            detail: "Not listed".to_string(),
            ratio_pct: None,
        }
    };

    let storage = if let Some(req) = storage_req {
        let max_free = specs.disks_free.iter().map(|(_, f)| *f).fold(0.0, f64::max);
        let ratio = ((max_free / req) * 100.0).round() as u16;
        let status = if max_free >= req {
            CheckStatus::Pass
        } else {
            CheckStatus::Fail
        };
        ComponentEval {
            status,
            detail: format!("{:.1} / {:.1} GB ({}%)", max_free, req, ratio),
            ratio_pct: Some(ratio),
        }
    } else {
        ComponentEval {
            status: CheckStatus::Info,
            detail: "Not listed".to_string(),
            ratio_pct: None,
        }
    };

    Some(TierReport {
        cpu,
        gpu,
        ram,
        storage,
    })
}

fn evaluate_game_data(data: SteamAppData, specs: &SystemSpecs, db: &HardwareDatabase) -> GameEvaluation {
    let raw_min_text = data
        .pc_requirements
        .as_ref()
        .and_then(|r| r.minimum.as_deref())
        .map(strip_html)
        .unwrap_or_else(|| "No minimum requirements listed on Steam.".to_string());

    let raw_rec_text = data
        .pc_requirements
        .as_ref()
        .and_then(|r| r.recommended.as_deref())
        .map(strip_html)
        .unwrap_or_else(|| "No recommended requirements listed on Steam.".to_string());

    let min_rep = build_tier_report(&raw_min_text, specs, db);
    let rec_rep = build_tier_report(&raw_rec_text, specs, db);

    let is_vr_only = data.categories.as_ref().map_or(false, |cats| {
        cats.iter()
            .any(|c| c.description.to_lowercase().contains("vr only"))
    });

    let vr_notice = if is_vr_only {
        Some("[VR ONLY] Requires a VR headset to play.".to_string())
    } else {
        None
    };

    let cover_art = data
        .header_image
        .as_deref()
        .and_then(|url| fetch_cover_halfblocks(url, 16, 4));

    let (verdict_text, verdict_color, storage_warning) = if let Some(ref min) = min_rep {
        let any_fail = min.cpu.status == CheckStatus::Fail
            || min.gpu.status == CheckStatus::Fail
            || min.ram.status == CheckStatus::Fail;
        let both_info = min.cpu.status == CheckStatus::Info && min.gpu.status == CheckStatus::Info;
        let any_info = min.cpu.status == CheckStatus::Info || min.gpu.status == CheckStatus::Info;

        let rec_ok = rec_rep.as_ref().map_or(false, |rec| {
            rec.cpu.status == CheckStatus::Pass
                && rec.gpu.status == CheckStatus::Pass
                && rec.ram.status == CheckStatus::Pass
        });

        let warn = if min.storage.status == CheckStatus::Fail {
            Some("LOW DISK SPACE: Free up storage before installing.".to_string())
        } else {
            None
        };

        if rec_ok {
            (
                "GREAT — Meets Recommended Specs".to_string(),
                Color::Green,
                warn,
            )
        } else if !any_fail && !any_info {
            (
                "PLAYABLE — Meets Minimum Specs (Low / Medium)".to_string(),
                Color::Yellow,
                warn,
            )
        } else if !any_fail && both_info {
            (
                "CHECK RAW SPECS [D] — Unrecognized CPU/GPU Format".to_string(),
                Color::Cyan,
                warn,
            )
        } else if !any_fail && any_info {
            (
                "LIKELY PLAYABLE — Partial Hardware Match [D]".to_string(),
                Color::Cyan,
                warn,
            )
        } else {
            (
                "BOTTLENECK — Below Minimum Requirements".to_string(),
                Color::Red,
                warn,
            )
        }
    } else {
        (
            "NO WINDOWS SPECS LISTED ON STEAM".to_string(),
            Color::DarkGray,
            None,
        )
    };

    GameEvaluation {
        game_name: data.name,
        minimum: min_rep,
        recommended: rec_rep,
        verdict_text,
        verdict_color,
        storage_warning,
        vr_notice,
        raw_min_text,
        raw_rec_text,
        cover_art,
    }
}

fn expand_common_abbreviations(query: &str) -> String {
    match query.trim().to_lowercase().as_str() {
        "gta" | "gtav" | "gta5" => "Grand Theft Auto".to_string(),
        "rdr" | "rdr2" => "Red Dead Redemption".to_string(),
        "cs2" | "csgo" | "cs" => "Counter-Strike".to_string(),
        "cod" => "Call of Duty".to_string(),
        "re4" => "Resident Evil 4".to_string(),
        "re2" => "Resident Evil 2".to_string(),
        "ac" => "Assassin's Creed".to_string(),
        "mhw" => "Monster Hunter World".to_string(),
        "mh wilds" => "Monster Hunter Wilds".to_string(),
        "bg3" => "Baldur's Gate 3".to_string(),
        _ => query.trim().to_string(),
    }
}

fn search_steam_game(query: &str) -> Result<Vec<SteamSearchResult>, Box<dyn std::error::Error>> {
    let expanded = expand_common_abbreviations(query);
    let encoded_query = expanded.replace(' ', "%20");
    let store_url = format!(
        "https://store.steampowered.com/api/storesearch/?term={}&l=english&cc=US",
        encoded_query
    );

    if let Ok(resp) = reqwest::blocking::get(&store_url) {
        if let Ok(parsed) = resp.json::<StoreSearchResponse>() {
            if !parsed.items.is_empty() {
                return Ok(parsed
                    .items
                    .into_iter()
                    .map(|item| SteamSearchResult {
                        appid: item.id.to_string(),
                        name: item.name,
                    })
                    .collect());
            }
        }
    }

    let fallback_url = format!(
        "https://steamcommunity.com/actions/SearchApps/{}",
        encoded_query
    );
    let results: Vec<SteamSearchResult> = reqwest::blocking::get(&fallback_url)?.json()?;
    Ok(results)
}

fn fetch_steam_requirements(app_id: &str) -> Result<SteamAppData, Box<dyn std::error::Error>> {
    let url = format!(
        "https://store.steampowered.com/api/appdetails?appids={}&l=english",
        app_id
    );
    let resp: HashMap<String, SteamAppResponse> = reqwest::blocking::get(&url)?.json()?;
    let app = resp.get(app_id).ok_or("App ID not found")?;
    if !app.success {
        return Err("Steam Store API failed to return app details".into());
    }
    app.data.clone().ok_or_else(|| "Empty game data".into())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = load_hardware_db();
    let specs = detect_hardware(&db);

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = AppState {
        specs,
        db,
        search_query: String::new(),
        search_selected_all: false,
        search_results: Vec::new(),
        list_state: ListState::default(),
        evaluation: None,
        status_message:
            "[Enter] Search Steam | [Ctrl+A] Select All | [M/R] Gauge | [D] Raw Specs | [?] Benchmark Info | [Esc] Quit"
                .to_string(),
        focus: FocusArea::SearchInput,
        gauge_tier: GaugeTier::Minimum,
        active_modal: ActiveModal::None,
    };

    let res = run_app(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Error: {:?}", err);
    }

    Ok(())
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut AppState,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            if app.active_modal != ActiveModal::None {
                match key.code {
                    KeyCode::Esc | KeyCode::Enter | KeyCode::Char('d') | KeyCode::Char('D') | KeyCode::Char('?') => {
                        app.active_modal = ActiveModal::None;
                    }
                    _ => {}
                }
                continue;
            }

            match key.code {
                KeyCode::Esc => return Ok(()),
                KeyCode::Char('?') => {
                    app.active_modal = ActiveModal::Methodology;
                }
                KeyCode::Tab => {
                    if app.focus == FocusArea::SearchInput && !app.search_results.is_empty() {
                        app.focus = FocusArea::ResultsList;
                        app.search_selected_all = false;
                    } else {
                        app.focus = FocusArea::SearchInput;
                        app.search_selected_all = !app.search_query.is_empty();
                    }
                }
                _ => match app.focus {
                    FocusArea::SearchInput => {
                        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
                        match key.code {
                            KeyCode::Char('a') | KeyCode::Char('A') if ctrl => {
                                if !app.search_query.is_empty() {
                                    app.search_selected_all = true;
                                }
                            }
                            KeyCode::Char('u') | KeyCode::Char('U') if ctrl => {
                                app.search_query.clear();
                                app.search_selected_all = false;
                            }
                            KeyCode::Backspace if ctrl => {
                                app.search_query.clear();
                                app.search_selected_all = false;
                            }
                            KeyCode::Char(c) if !ctrl && c != '?' => {
                                if app.search_selected_all {
                                    app.search_query.clear();
                                    app.search_selected_all = false;
                                }
                                app.search_query.push(c);
                            }
                            KeyCode::Backspace => {
                                if app.search_selected_all {
                                    app.search_query.clear();
                                    app.search_selected_all = false;
                                } else {
                                    app.search_query.pop();
                                }
                            }
                            KeyCode::Left | KeyCode::Right | KeyCode::Home | KeyCode::End => {
                                app.search_selected_all = false;
                            }
                            KeyCode::Down if !app.search_results.is_empty() => {
                                app.focus = FocusArea::ResultsList;
                                app.search_selected_all = false;
                            }
                            KeyCode::Enter => {
                                app.search_selected_all = false;
                                if !app.search_query.trim().is_empty() {
                                    app.status_message =
                                        format!("Searching Steam Store for '{}'...", app.search_query);
                                    terminal.draw(|f| ui(f, app))?;
                                    match search_steam_game(&app.search_query) {
                                        Ok(results) => {
                                            app.search_results = results.into_iter().take(15).collect();
                                            if app.search_results.is_empty() {
                                                app.list_state.select(None);
                                                app.status_message =
                                                    "No Steam games found. Try another title.".to_string();
                                            } else {
                                                app.list_state.select(Some(0));
                                                app.focus = FocusArea::ResultsList;
                                                app.status_message =
                                                    "[↑/↓] Select | [Enter] Check Specs | [M/R] Gauge | [D] Raw | [?] Benchmark Info | [Tab] Search"
                                                        .to_string();
                                            }
                                        }
                                        Err(e) => {
                                            app.status_message = format!("Steam connection error: {}", e);
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    FocusArea::ResultsList => match key.code {
                        KeyCode::Down => {
                            if !app.search_results.is_empty() {
                                let i = match app.list_state.selected() {
                                    Some(i) => (i + 1) % app.search_results.len(),
                                    None => 0,
                                };
                                app.list_state.select(Some(i));
                            }
                        }
                        KeyCode::Up => {
                            if !app.search_results.is_empty() {
                                let i = match app.list_state.selected() {
                                    Some(i) => {
                                        if i == 0 {
                                            app.search_results.len() - 1
                                        } else {
                                            i - 1
                                        }
                                    }
                                    None => 0,
                                };
                                app.list_state.select(Some(i));
                            }
                        }
                        KeyCode::Char('m') | KeyCode::Char('M') => {
                            app.gauge_tier = GaugeTier::Minimum;
                        }
                        KeyCode::Char('r') | KeyCode::Char('R') => {
                            app.gauge_tier = GaugeTier::Recommended;
                        }
                        KeyCode::Char(' ') => {
                            app.gauge_tier = match app.gauge_tier {
                                GaugeTier::Minimum => GaugeTier::Recommended,
                                GaugeTier::Recommended => GaugeTier::Minimum,
                            };
                        }
                        KeyCode::Char('d') | KeyCode::Char('D') => {
                            if app.evaluation.is_some() {
                                app.active_modal = ActiveModal::RawSpecs;
                            }
                        }
                        KeyCode::Enter => {
                            if let Some(idx) = app.list_state.selected() {
                                if let Some(game) = app.search_results.get(idx).cloned() {
                                    app.status_message =
                                        format!("Fetching Steam specs & cover for '{}'...", game.name);
                                    terminal.draw(|f| ui(f, app))?;
                                    match fetch_steam_requirements(&game.appid) {
                                        Ok(data) => {
                                            app.evaluation =
                                                Some(evaluate_game_data(data, &app.specs, &app.db));
                                            app.status_message =
                                                "[↑/↓] Browse | [M/R/Space] Gauge Min/Rec | [D] Raw Specs | [?] Benchmark Info | [Tab] New Search"
                                                    .to_string();
                                        }
                                        Err(e) => {
                                            app.status_message = format!("Failed to fetch Steam specs: {}", e);
                                        }
                                    }
                                }
                            }
                        }
                        KeyCode::Char('/') => {
                            app.focus = FocusArea::SearchInput;
                            app.search_selected_all = !app.search_query.is_empty();
                        }
                        _ => {}
                    },
                },
            }
        }
    }
}

fn ui(f: &mut Frame, app: &mut AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(1),
        ])
        .split(f.area());

    let disks_str = app
        .specs
        .disks_free
        .iter()
        .map(|(m, free)| format!("{} {:.1}GB", m, free))
        .collect::<Vec<_>>()
        .join(" | ");

    let cpu_idx_str = app
        .specs
        .cpu_score
        .map_or("N/A".to_string(), |s| s.to_string());
    let gpu_idx_str = app
        .specs
        .gpu_score
        .map_or("N/A".to_string(), |s| s.to_string());

    let hw_lines = vec![
        Line::from(vec![
            Span::styled(" CPU : ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(format!("{} ", app.specs.cpu_name)),
            Span::styled(
                format!("[Gaming Index: {}]", cpu_idx_str),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled(" GPU : ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(format!("{} ", app.specs.gpu_name)),
            Span::styled(
                format!("[Gaming Index: {}]", gpu_idx_str),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled(" RAM : ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(format!("{:.1} GB   ", app.specs.total_ram_gb)),
            Span::styled("FREE DISK : ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(format!("{}   ", disks_str)),
            Span::styled(
                "(Index Basis: 3DMark/PassMark Gaming Curve — Press [?] for details)",
                Style::default().fg(Color::DarkGray),
            ),
        ]),
    ];

    let hw_block = Paragraph::new(hw_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" CAN THIS STEAM RUN ? v0.2.0 — LOCAL PC SPECS "),
    );
    f.render_widget(hw_block, chunks[0]);

    let search_border_style = if app.focus == FocusArea::SearchInput {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let search_line = if app.focus == FocusArea::SearchInput {
        if app.search_selected_all && !app.search_query.is_empty() {
            Line::from(vec![
                Span::styled(
                    app.search_query.clone(),
                    Style::default().bg(Color::Blue).fg(Color::White),
                ),
                Span::raw("▌"),
            ])
        } else {
            Line::from(format!("{}▌", app.search_query))
        }
    } else {
        Line::from(app.search_query.clone())
    };

    let search_input = Paragraph::new(search_line).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(search_border_style)
            .title(" Search Steam Store (Enter to Search | Ctrl+A to Select All) "),
    );
    f.render_widget(search_input, chunks[1]);

    let main_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(33), Constraint::Percentage(67)])
        .split(chunks[2]);

    let list_border = if app.focus == FocusArea::ResultsList {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let max_list_chars = (main_cols[0].width as usize).saturating_sub(5);
    let items: Vec<ListItem> = app
        .search_results
        .iter()
        .map(|g| ListItem::new(format!(" {}", truncate_with_ellipsis(&g.name, max_list_chars))))
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(list_border)
                .title(" Steam Search Results (↑/↓) "),
        )
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");
    f.render_stateful_widget(list, main_cols[0], &mut app.list_state);

    render_evaluation_panel(f, main_cols[1], &app.evaluation, app.gauge_tier);

    let footer_max = (chunks[3].width as usize).saturating_sub(2);
    let footer = Paragraph::new(format!(" {}", truncate_with_ellipsis(&app.status_message, footer_max)))
        .style(Style::default().fg(Color::Gray));
    f.render_widget(footer, chunks[3]);

    match app.active_modal {
        ActiveModal::RawSpecs => {
            if let Some(ref eval) = app.evaluation {
                render_raw_specs_modal(f, f.area(), eval);
            }
        }
        ActiveModal::Methodology => {
            render_methodology_modal(f, f.area());
        }
        ActiveModal::None => {}
    }
}

fn render_evaluation_panel(
    f: &mut Frame,
    area: Rect,
    eval_opt: &Option<GameEvaluation>,
    gauge_tier: GaugeTier,
) {
    let outer_block = Block::default()
        .borders(Borders::ALL)
        .title(" Compatibility Analysis (Source: Steam Store API) [D: Raw Specs | ?: Methodology] ");

    let inner_area = outer_block.inner(area);
    f.render_widget(outer_block, area);

    let Some(eval) = eval_opt else {
        let placeholder = Paragraph::new(
            "\n  Select a game from the Steam search results on the left and press [Enter].",
        )
        .style(Style::default().fg(Color::DarkGray));
        f.render_widget(placeholder, inner_area);
        return;
    };

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(4),
            Constraint::Length(5),
            Constraint::Min(7),
        ])
        .split(inner_area);

    let text_area = if let Some(ref art_lines) = eval.cover_art {
        let top_cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(18), Constraint::Min(10)])
            .split(rows[0]);

        f.render_widget(Paragraph::new(art_lines.clone()), top_cols[0]);
        top_cols[1]
    } else {
        rows[0]
    };

    let max_banner_w = (text_area.width as usize).saturating_sub(11);
    let mut verdict_lines = vec![
        Line::from(vec![
            Span::styled(" GAME    : ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                truncate_with_ellipsis(&eval.game_name, max_banner_w),
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled(" VERDICT : ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                truncate_with_ellipsis(&eval.verdict_text, max_banner_w),
                Style::default().fg(eval.verdict_color).add_modifier(Modifier::BOLD),
            ),
        ]),
    ];

    if let Some(ref vr) = eval.vr_notice {
        verdict_lines.push(Line::from(Span::styled(
            format!(" {}", truncate_with_ellipsis(vr, max_banner_w + 8)),
            Style::default().fg(Color::LightCyan),
        )));
    } else if let Some(ref warn) = eval.storage_warning {
        verdict_lines.push(Line::from(Span::styled(
            format!(" {}", truncate_with_ellipsis(warn, max_banner_w + 8)),
            Style::default().fg(Color::LightRed),
        )));
    }
    f.render_widget(Paragraph::new(verdict_lines), text_area);

    let (active_tier, tier_label) = match gauge_tier {
        GaugeTier::Recommended if eval.recommended.is_some() => (eval.recommended.as_ref(), "Recommended"),
        _ => (eval.minimum.as_ref(), "Minimum"),
    };

    if let Some(tier) = active_tier {
        let gauge_cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(rows[1]);

        render_perf_gauge(f, gauge_cols[0], &format!("CPU vs {} [M/R]", tier_label), &tier.cpu);
        render_perf_gauge(f, gauge_cols[1], &format!("GPU vs {} [M/R]", tier_label), &tier.gpu);
    }

    let header = Row::new(vec!["Component", "Minimum", "Recommended"])
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .bottom_margin(1);

    // Hitung lebar teks bersih per kolom (dikurangi lebar badge "[PASS] " = 7 karakter)
    let col_detail_max = ((rows[2].width as usize).saturating_sub(13) / 2)
        .saturating_sub(8)
        .max(14);

    let build_wrapped_cell = |comp: Option<&ComponentEval>| -> (Cell<'static>, u16) {
        match comp {
            Some(c) => {
                let wrapped = wrap_text_lines(&c.detail, col_detail_max);
                let line_count = wrapped.len().max(1) as u16;
                let mut lines = Vec::with_capacity(wrapped.len());
                for (idx, line_str) in wrapped.into_iter().enumerate() {
                    if idx == 0 {
                        lines.push(Line::from(vec![
                            Span::styled(
                                format!("[{}] ", c.status.label()),
                                Style::default().fg(c.status.color()).add_modifier(Modifier::BOLD),
                            ),
                            Span::raw(line_str),
                        ]));
                    } else {
                        lines.push(Line::from(vec![
                            Span::raw("       "),
                            Span::raw(line_str),
                        ]));
                    }
                }
                (Cell::from(lines), line_count)
            }
            None => (
                Cell::from(Span::styled("-", Style::default().fg(Color::DarkGray))),
                1,
            ),
        }
    };

    let min_ref = eval.minimum.as_ref();
    let rec_ref = eval.recommended.as_ref();

    let make_row = |label: &'static str,
                    min_c: Option<&ComponentEval>,
                    rec_c: Option<&ComponentEval>|
     -> Row<'static> {
        let (cell_min, h_min) = build_wrapped_cell(min_c);
        let (cell_rec, h_rec) = build_wrapped_cell(rec_c);
        let row_h = h_min.max(h_rec);
        Row::new(vec![Cell::from(label), cell_min, cell_rec]).height(row_h)
    };

    let table_rows = vec![
        make_row("CPU", min_ref.map(|m| &m.cpu), rec_ref.map(|r| &r.cpu)),
        make_row("GPU", min_ref.map(|m| &m.gpu), rec_ref.map(|r| &r.gpu)),
        make_row("RAM", min_ref.map(|m| &m.ram), rec_ref.map(|r| &r.ram)),
        make_row(
            "Storage",
            min_ref.map(|m| &m.storage),
            rec_ref.map(|r| &r.storage),
        ),
    ];

    let table = Table::new(
        table_rows,
        [
            Constraint::Length(10),
            Constraint::Percentage(45),
            Constraint::Percentage(45),
        ],
    )
    .header(header)
    .block(Block::default().borders(Borders::TOP).title(" Specs Breakdown "));

    f.render_widget(table, rows[2]);
}

fn render_perf_gauge(f: &mut Frame, area: Rect, title: &str, eval: &ComponentEval) {
    let pct = eval.ratio_pct.unwrap_or(0);
    let clamped_pct = pct.min(100);
    let label_text = match eval.ratio_pct {
        Some(p) => format!("{}% ({})", p, eval.status.label()),
        None => "N/A".to_string(),
    };

    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title(format!(" {} ", title)))
        .gauge_style(
            Style::default()
                .fg(eval.status.color())
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .percent(clamped_pct)
        .label(Span::styled(
            label_text,
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
        ));

    f.render_widget(gauge, area);
}

fn render_raw_specs_modal(f: &mut Frame, area: Rect, eval: &GameEvaluation) {
    let popup_area = centered_rect(76, 72, area);
    f.render_widget(Clear, popup_area);

    let outer = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow))
        .title(format!(
            " Raw Steam Store Specs: {} [Esc / D to close] ",
            eval.game_name
        ));

    let inner = outer.inner(popup_area);
    f.render_widget(outer, popup_area);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .margin(1)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner);

    let min_box = Paragraph::new(eval.raw_min_text.clone())
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" MINIMUM (Steam Store) "),
        );
    f.render_widget(min_box, cols[0]);

    let rec_box = Paragraph::new(eval.raw_rec_text.clone())
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" RECOMMENDED (Steam Store) "),
        );
    f.render_widget(rec_box, cols[1]);
}

fn render_methodology_modal(f: &mut Frame, area: Rect) {
    let popup_area = centered_rect(72, 65, area);
    f.render_widget(Clear, popup_area);

    let outer = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .title(" Data Sources & Benchmark Methodology [Esc / ? to close] ");

    let inner = outer.inner(popup_area);
    f.render_widget(outer, popup_area);

    let content = vec![
        Line::from(Span::styled(
            "1. Game Metadata & System Requirements",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from("   Fetched live from official Steam Store APIs (storesearch & appdetails)."),
        Line::from(""),
        Line::from(Span::styled(
            "2. GPU Gaming Index (Embedded Reference Curve)",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from("   Normalized from 1080p rasterization benchmarks (3DMark Time Spy Graphics"),
        Line::from("   & TechPowerUp Relative Performance), with separate Laptop vs. Desktop weights."),
        Line::from(""),
        Line::from(Span::styled(
            "3. CPU Gaming Index (Embedded Reference Curve)",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from("   Curated from PassMark CPU Mark & 3DMark CPU Profile, weighted toward"),
        Line::from("   single-core gaming workloads rather than raw multi-core server throughput."),
        Line::from(""),
        Line::from(Span::styled(
            "4. Compatibility Thresholds",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from("   • PASS  (>= 100%) : Meets or exceeds target hardware tier."),
        Line::from("   • CLOSE (85%-99%) : Playable with lowered resolution/graphics settings."),
        Line::from("   • FAIL  (< 85%)   : Likely bottlenecked below target tier."),
    ];

    let body = Paragraph::new(content)
        .wrap(Wrap { trim: true })
        .block(Block::default().borders(Borders::NONE));

    let padded = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Min(1)])
        .split(inner)[0];

    f.render_widget(body, padded);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}