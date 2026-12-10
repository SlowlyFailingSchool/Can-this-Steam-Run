use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Gauge, List, ListItem, ListState, Paragraph, Row, Table},
    Frame, Terminal,
};
use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::io;
use sysinfo::{Disks, System};
use wmi::{COMLibrary, WMIConnection};

const HARDWARE_DB_JSON: &str = include_str!("hardware_db.json");

#[derive(Deserialize, Debug)]
struct HardwareDatabase {
    gpus: HashMap<String, u32>,
    cpus: HashMap<String, u32>,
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

#[derive(Deserialize, Debug, Clone)]
struct SteamAppResponse {
    success: bool,
    data: Option<SteamAppData>,
}

#[derive(Deserialize, Debug, Clone)]
struct SteamAppData {
    name: String,
    pc_requirements: Option<PcRequirements>,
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
    Borderline,
    Fail,
    Unknown,
}

impl CheckStatus {
    fn label(&self) -> &'static str {
        match self {
            CheckStatus::Pass => "LOLOS",
            CheckStatus::Borderline => "MEPET",
            CheckStatus::Fail => "KURANG",
            CheckStatus::Unknown => "INFO",
        }
    }

    fn color(&self) -> Color {
        match self {
            CheckStatus::Pass => Color::Green,
            CheckStatus::Borderline => Color::Yellow,
            CheckStatus::Fail => Color::Red,
            CheckStatus::Unknown => Color::Cyan,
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
}

#[derive(PartialEq, Eq)]
enum FocusArea {
    SearchInput,
    ResultsList,
}

struct AppState {
    specs: SystemSpecs,
    db: HardwareDatabase,
    search_query: String,
    search_results: Vec<SteamSearchResult>,
    list_state: ListState,
    evaluation: Option<GameEvaluation>,
    status_message: String,
    focus: FocusArea,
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

    let cpu_score = find_hardware_score(&cpu_name, &db.cpus).map(|(_, s)| s);
    let gpu_score = find_hardware_score(&gpu_name, &db.gpus).map(|(_, s)| s);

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
    let mut s = raw.to_lowercase();
    let re_parens = Regex::new(r"\([^)]*\)").unwrap();
    s = re_parens.replace_all(&s, " ").to_string();

    let re_ghz = Regex::new(r"@.*|\b\d+[.,]\d+\s*ghz\b|\b\d+\s*ghz\b").unwrap();
    s = re_ghz.replace_all(&s, " ").to_string();

    let re_noise = Regex::new(
        r"\b(cpu|processor|graphics|nvidia|geforce|amd|radeon|intel|core|laptop gpu|or equivalent|or better|vram)\b",
    )
    .unwrap();
    s = re_noise.replace_all(&s, " ").to_string();

    let re_vram = Regex::new(r"\b\d+\s*gb\b").unwrap();
    s = re_vram.replace_all(&s, " ").to_string();

    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn find_hardware_score(raw_name: &str, db_map: &HashMap<String, u32>) -> Option<(String, u32)> {
    let normalized = normalize_hw_name(raw_name);
    if normalized.is_empty() {
        return None;
    }

    if let Some(&score) = db_map.get(&normalized) {
        return Some((normalized, score));
    }

    let mut best_match: Option<(String, u32)> = None;
    for (key, &score) in db_map {
        if (normalized.contains(key) || key.contains(&normalized)) && normalized.len() >= 4 {
            match &best_match {
                None => best_match = Some((key.clone(), score)),
                Some((prev_key, _)) if key.len() > prev_key.len() => {
                    best_match = Some((key.clone(), score));
                }
                _ => {}
            }
        }
    }
    best_match
}

fn evaluate_component(
    req_line: &str,
    user_score: Option<u32>,
    db_map: &HashMap<String, u32>,
) -> ComponentEval {
    let re_split = Regex::new(r"(?i)\s+(?:or|/)\s+").unwrap();
    let candidates: Vec<&str> = re_split.split(req_line).collect();

    let mut min_req_score: Option<(String, u32)> = None;
    for cand in candidates {
        if let Some((matched_name, score)) = find_hardware_score(cand, db_map) {
            match min_req_score {
                None => min_req_score = Some((matched_name, score)),
                Some((_, prev_score)) if score < prev_score => {
                    min_req_score = Some((matched_name, score));
                }
                _ => {}
            }
        }
    }

    match (user_score, min_req_score) {
        (Some(u_score), Some((req_name, r_score))) => {
            let ratio = ((u_score as f64 / r_score as f64) * 100.0).round() as u16;
            let status = if u_score >= r_score {
                CheckStatus::Pass
            } else if ratio >= 85 {
                CheckStatus::Borderline
            } else {
                CheckStatus::Fail
            };
            ComponentEval {
                status,
                detail: format!("{} vs {} ({})", u_score, r_score, req_name),
                ratio_pct: Some(ratio),
            }
        }
        (None, _) => ComponentEval {
            status: CheckStatus::Unknown,
            detail: "Hardware lokal tidak di DB".to_string(),
            ratio_pct: None,
        },
        (_, None) => ComponentEval {
            status: CheckStatus::Unknown,
            detail: req_line.trim().to_string(),
            ratio_pct: None,
        },
    }
}

fn extract_field(req_text: &str, field_name: &str) -> Option<String> {
    for line in req_text.lines() {
        let trimmed = line.trim();
        if trimmed
            .to_lowercase()
            .starts_with(&format!("{}:", field_name.to_lowercase()))
        {
            let val = trimmed[field_name.len() + 1..].trim();
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    None
}

fn extract_gb_value(req_text: &str, keyword: &str) -> Option<f64> {
    let pattern = format!(r"(?i){}:\s*(\d+(?:\.\d+)?)\s*GB", keyword);
    let re = Regex::new(&pattern).unwrap();
    re.captures(req_text)
        .and_then(|cap| cap.get(1))
        .and_then(|m| m.as_str().parse::<f64>().ok())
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
        if lines[i].ends_with(':') && i + 1 < lines.len() {
            merged.push(format!("{} {}", lines[i], lines[i + 1]));
            i += 2;
        } else {
            merged.push(lines[i].clone());
            i += 1;
        }
    }
    merged.join("\n")
}

fn build_tier_report(raw_html: &str, specs: &SystemSpecs, db: &HardwareDatabase) -> Option<TierReport> {
    let clean_text = strip_html(raw_html);
    let cpu_req = extract_field(&clean_text, "Processor");
    let gpu_req = extract_field(&clean_text, "Graphics");
    let ram_req = extract_gb_value(&clean_text, "Memory");
    let storage_req = extract_gb_value(&clean_text, "Storage");

    if cpu_req.is_none() && gpu_req.is_none() && ram_req.is_none() && storage_req.is_none() {
        return None;
    }

    let cpu = cpu_req
        .map(|req| evaluate_component(&req, specs.cpu_score, &db.cpus))
        .unwrap_or(ComponentEval {
            status: CheckStatus::Unknown,
            detail: "Tidak dicantumkan".to_string(),
            ratio_pct: None,
        });

    let gpu = gpu_req
        .map(|req| evaluate_component(&req, specs.gpu_score, &db.gpus))
        .unwrap_or(ComponentEval {
            status: CheckStatus::Unknown,
            detail: "Tidak dicantumkan".to_string(),
            ratio_pct: None,
        });

    let ram = if let Some(req) = ram_req {
        let ratio = ((specs.total_ram_gb / req) * 100.0).round() as u16;
        // Toleransi 0.5 GB untuk alokasi hardware OS (misal 15.8 GB dianggap lolos 16 GB)
        let status = if specs.total_ram_gb >= req - 0.5 {
            CheckStatus::Pass
        } else {
            CheckStatus::Fail
        };
        ComponentEval {
            status,
            detail: format!("{:.1} GB / {:.0} GB", specs.total_ram_gb, req),
            ratio_pct: Some(ratio),
        }
    } else {
        ComponentEval {
            status: CheckStatus::Unknown,
            detail: "Tidak dicantumkan".to_string(),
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
            detail: format!("{:.1} GB / {:.0} GB", max_free, req),
            ratio_pct: Some(ratio),
        }
    } else {
        ComponentEval {
            status: CheckStatus::Unknown,
            detail: "Tidak dicantumkan".to_string(),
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
    let min_rep = data
        .pc_requirements
        .as_ref()
        .and_then(|r| r.minimum.as_deref())
        .and_then(|html| build_tier_report(html, specs, db));

    let rec_rep = data
        .pc_requirements
        .as_ref()
        .and_then(|r| r.recommended.as_deref())
        .and_then(|html| build_tier_report(html, specs, db));

    let (verdict_text, verdict_color, storage_warning) = if let Some(ref min) = min_rep {
        let any_fail = min.cpu.status == CheckStatus::Fail
            || min.gpu.status == CheckStatus::Fail
            || min.ram.status == CheckStatus::Fail;
        let any_unknown =
            min.cpu.status == CheckStatus::Unknown || min.gpu.status == CheckStatus::Unknown;

        let rec_ok = rec_rep.as_ref().map_or(false, |rec| {
            rec.cpu.status == CheckStatus::Pass
                && rec.gpu.status == CheckStatus::Pass
                && rec.ram.status == CheckStatus::Pass
        });

        let warn = if min.storage.status == CheckStatus::Fail {
            Some("PERINGATAN DISK: Ruang penyimpanan kosong tidak mencukupi untuk instalasi.".to_string())
        } else {
            None
        };

        if rec_ok {
            (
                "SANGAT LANCAR — Memenuhi Spesifikasi Recommended".to_string(),
                Color::Green,
                warn,
            )
        } else if !any_fail && !any_unknown {
            (
                "BISA DIMAINKAN — Memenuhi Minimum (Setting Low / Medium)".to_string(),
                Color::Yellow,
                warn,
            )
        } else if !any_fail && any_unknown {
            (
                "KEMUNGKINAN BISA — Sebagian Hardware Belum Ada di DB".to_string(),
                Color::Cyan,
                warn,
            )
        } else {
            (
                "BERAT / BOTTLENECK — Ada Komponen di Bawah Syarat Minimum".to_string(),
                Color::Red,
                warn,
            )
        }
    } else {
        (
            "DATA SPESIFIKASI TIDAK TERSEDIA DI STEAM".to_string(),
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
    }
}

fn search_steam_game(query: &str) -> Result<Vec<SteamSearchResult>, Box<dyn std::error::Error>> {
    let encoded_query = query.trim().replace(' ', "%20");
    let url = format!(
        "https://steamcommunity.com/actions/SearchApps/{}",
        encoded_query
    );
    let results: Vec<SteamSearchResult> = reqwest::blocking::get(&url)?.json()?;
    Ok(results)
}

fn fetch_steam_requirements(app_id: &str) -> Result<SteamAppData, Box<dyn std::error::Error>> {
    let url = format!(
        "https://store.steampowered.com/api/appdetails?appids={}&l=english",
        app_id
    );
    let resp: HashMap<String, SteamAppResponse> = reqwest::blocking::get(&url)?.json()?;
    let app = resp.get(app_id).ok_or("App ID tidak ditemukan")?;
    if !app.success {
        return Err("Steam API gagal mengambil detail game".into());
    }
    app.data.clone().ok_or_else(|| "Data game kosong".into())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db: HardwareDatabase = serde_json::from_str(HARDWARE_DB_JSON)?;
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
        search_results: Vec::new(),
        list_state: ListState::default(),
        evaluation: None,
        status_message: "Ketik nama game lalu tekan [Enter] untuk mencari. [Tab] ganti panel | [Esc] keluar.".to_string(),
        focus: FocusArea::SearchInput,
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

            match key.code {
                KeyCode::Esc => return Ok(()),
                KeyCode::Tab => {
                    app.focus = if app.focus == FocusArea::SearchInput && !app.search_results.is_empty() {
                        FocusArea::ResultsList
                    } else {
                        FocusArea::SearchInput
                    };
                }
                _ => match app.focus {
                    FocusArea::SearchInput => match key.code {
                        KeyCode::Char(c) => {
                            app.search_query.push(c);
                        }
                        KeyCode::Backspace => {
                            app.search_query.pop();
                        }
                        KeyCode::Enter => {
                            if !app.search_query.trim().is_empty() {
                                app.status_message = format!("Mencari '{}' di Steam...", app.search_query);
                                terminal.draw(|f| ui(f, app))?;
                                match search_steam_game(&app.search_query) {
                                    Ok(results) => {
                                        app.search_results = results.into_iter().take(12).collect();
                                        if app.search_results.is_empty() {
                                            app.list_state.select(None);
                                            app.status_message = "Game tidak ditemukan. Coba kata kunci lain.".to_string();
                                        } else {
                                            app.list_state.select(Some(0));
                                            app.focus = FocusArea::ResultsList;
                                            app.status_message = "Gunakan panah [↑/↓] pilih game, [Enter] cek spek, [Tab] ketik ulang.".to_string();
                                        }
                                    }
                                    Err(e) => {
                                        app.status_message = format!("Gagal terhubung ke Steam: {}", e);
                                    }
                                }
                            }
                        }
                        _ => {}
                    },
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
                        KeyCode::Enter => {
                            if let Some(idx) = app.list_state.selected() {
                                if let Some(game) = app.search_results.get(idx).cloned() {
                                    app.status_message = format!("Mengunduh spesifikasi '{}'...", game.name);
                                    terminal.draw(|f| ui(f, app))?;
                                    match fetch_steam_requirements(&game.appid) {
                                        Ok(data) => {
                                            app.evaluation = Some(evaluate_game_data(data, &app.specs, &app.db));
                                            app.status_message = "Evaluasi selesai! [↑/↓] pilih game lain | [Tab] pencarian baru | [Esc] keluar.".to_string();
                                        }
                                        Err(e) => {
                                            app.status_message = format!("Gagal ambil detail game: {}", e);
                                        }
                                    }
                                }
                            }
                        }
                        KeyCode::Char('/') => {
                            app.focus = FocusArea::SearchInput;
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
            Constraint::Length(5), // Header Hardware
            Constraint::Length(3), // Search Box
            Constraint::Min(10),   // Main Content (List + Evaluation)
            Constraint::Length(1), // Status Footer
        ])
        .split(f.area());

    // 1. Hardware Header
    let disks_str = app
        .specs
        .disks_free
        .iter()
        .map(|(m, free)| format!("{} {:.1}GB", m, free))
        .collect::<Vec<_>>()
        .join(" | ");

    let hw_lines = vec![
        Line::from(vec![
            Span::styled(" CPU : ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(format!(
                "{} (Skor: {})",
                app.specs.cpu_name,
                app.specs.cpu_score.map_or("N/A".to_string(), |s| s.to_string())
            )),
        ]),
        Line::from(vec![
            Span::styled(" GPU : ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(format!(
                "{} (Skor: {})",
                app.specs.gpu_name,
                app.specs.gpu_score.map_or("N/A".to_string(), |s| s.to_string())
            )),
        ]),
        Line::from(vec![
            Span::styled(" RAM : ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(format!("{:.1} GB   ", app.specs.total_ram_gb)),
            Span::styled("DISK FREE : ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(disks_str),
        ]),
    ];

let hw_block = Paragraph::new(hw_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" CAN THIS GAME RUN ? — SPESIFIKASI PC "),
    );
    f.render_widget(hw_block, chunks[0]);

    // 2. Search Input
    let search_border_style = if app.focus == FocusArea::SearchInput {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let search_text = if app.focus == FocusArea::SearchInput {
        format!("{}▌", app.search_query)
    } else {
        app.search_query.clone()
    };

    let search_input = Paragraph::new(search_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(search_border_style)
            .title(" Cari Game Steam (Tekan Enter) "),
    );
    f.render_widget(search_input, chunks[1]);

    // 3. Main Split: Kiri (Daftar Game), Kanan (Hasil Evaluasi & Bar)
    let main_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(34), Constraint::Percentage(66)])
        .split(chunks[2]);

    // Panel Kiri: Results List
    let list_border = if app.focus == FocusArea::ResultsList {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let items: Vec<ListItem> = app
        .search_results
        .iter()
        .map(|g| ListItem::new(format!(" {}", g.name)))
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(list_border)
                .title(" Hasil Pencarian (↑/↓) "),
        )
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");
    f.render_stateful_widget(list, main_cols[0], &mut app.list_state);

    // Panel Kanan: Evaluasi & Performance Bars
    render_evaluation_panel(f, main_cols[1], &app.evaluation);

    // 4. Footer Status
    let footer = Paragraph::new(format!(" {}", app.status_message))
        .style(Style::default().fg(Color::Gray));
    f.render_widget(footer, chunks[3]);
}

fn render_evaluation_panel(f: &mut Frame, area: Rect, eval_opt: &Option<GameEvaluation>) {
    let outer_block = Block::default()
        .borders(Borders::ALL)
        .title(" Analisis Performa & Kompatibilitas ");

    let inner_area = outer_block.inner(area);
    f.render_widget(outer_block, area);

    let Some(eval) = eval_opt else {
        let placeholder = Paragraph::new("\n  Pilih game di panel kiri dan tekan [Enter] untuk melihat analisis.")
            .style(Style::default().fg(Color::DarkGray));
        f.render_widget(placeholder, inner_area);
        return;
    };

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Game Title & Verdict
            Constraint::Length(6), // Performance Gauges (CPU & GPU)
            Constraint::Min(7),    // Comparison Table
        ])
        .split(inner_area);

    // A. Verdict Banner
    let mut verdict_lines = vec![
        Line::from(vec![
            Span::styled(" GAME   : ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(&eval.game_name, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled(" VONIS  : ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                &eval.verdict_text,
                Style::default().fg(eval.verdict_color).add_modifier(Modifier::BOLD),
            ),
        ]),
    ];
    if let Some(ref warn) = eval.storage_warning {
        verdict_lines.push(Line::from(Span::styled(
            format!(" {}", warn),
            Style::default().fg(Color::LightRed),
        )));
    }
    f.render_widget(Paragraph::new(verdict_lines), rows[0]);

    // B. Performance Gauges (Rasio terhadap Minimum)
    if let Some(ref min) = eval.minimum {
        let gauge_cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(rows[1]);

        render_perf_gauge(f, gauge_cols[0], "CPU vs Minimum", &min.cpu);
        render_perf_gauge(f, gauge_cols[1], "GPU vs Minimum", &min.gpu);
    }

    // C. Tabel Perbandingan Minimum vs Recommended
    let header = Row::new(vec!["Komponen", "Minimum", "Recommended"])
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .bottom_margin(1);

    let make_cell = |comp: Option<&ComponentEval>| -> Cell<'static> {
        match comp {
            Some(c) => Cell::from(Line::from(vec![
                Span::styled(
                    format!("[{}] ", c.status.label()),
                    Style::default().fg(c.status.color()).add_modifier(Modifier::BOLD),
                ),
                Span::raw(c.detail.clone()),
            ])),
            None => Cell::from(Span::styled("-", Style::default().fg(Color::DarkGray))),
        }
    };

    let min_ref = eval.minimum.as_ref();
    let rec_ref = eval.recommended.as_ref();

    let table_rows = vec![
        Row::new(vec![
            Cell::from("CPU"),
            make_cell(min_ref.map(|m| &m.cpu)),
            make_cell(rec_ref.map(|r| &r.cpu)),
        ]),
        Row::new(vec![
            Cell::from("GPU"),
            make_cell(min_ref.map(|m| &m.gpu)),
            make_cell(rec_ref.map(|r| &r.gpu)),
        ]),
        Row::new(vec![
            Cell::from("RAM"),
            make_cell(min_ref.map(|m| &m.ram)),
            make_cell(rec_ref.map(|r| &r.ram)),
        ]),
        Row::new(vec![
            Cell::from("Storage"),
            make_cell(min_ref.map(|m| &m.storage)),
            make_cell(rec_ref.map(|r| &r.storage)),
        ]),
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
    .block(Block::default().borders(Borders::TOP).title(" Detail Syarat "));

    f.render_widget(table, rows[2]);
}

fn render_perf_gauge(f: &mut Frame, area: Rect, title: &str, eval: &ComponentEval) {
    let pct = eval.ratio_pct.unwrap_or(0);
    let clamped_pct = pct.min(100);
    let label = match eval.ratio_pct {
        Some(p) => format!("{}% ({})", p, eval.status.label()),
        None => "N/A".to_string(),
    };

    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title(format!(" {} ", title)))
        .gauge_style(Style::default().fg(eval.status.color()).bg(Color::DarkGray))
        .percent(clamped_pct)
        .label(label);

    f.render_widget(gauge, area);
}