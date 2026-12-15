use comfy_table::{
    Attribute, Cell, Color, ContentArrangement, ContentLineStyle, LineStyle, Table, TableStyle
};
use owo_colors::OwoColorize;

#[allow(dead_code)]
pub mod icons {
    pub const WIFI: &str = "\u{f05a9}";
    pub const ETHERNET: &str = "\u{f0200}";
    pub const NETWORK: &str = "\u{f0317}";
    pub const HOTSPOT: &str = "\u{f0003}";
    pub const SHIELD: &str = "\u{f0498}";

    pub const ACTIVE: &str = "●";
    pub const IDLE: &str = "○";
    pub const OK: &str = "✔";
    pub const WARN: &str = "⚠";
    pub const ERR: &str = "✕";
}

pub const CLEAN_STYLE: TableStyle = TableStyle::new()
    .top_border(LineStyle::new('╭', '─', '─', '╮'))
    .header_lines(ContentLineStyle::new('│', ' ', '│'))
    .header_separator(LineStyle::new('├', '─', '─', '┤'))
    .content_lines(ContentLineStyle::new('│', ' ', '│'))
    .bottom_border(LineStyle::new('╰', '─', '─', '╯'));

pub fn term_width() -> u16 {
    Table::new().width().unwrap_or(100)
}

pub fn new_table(headers: &[&str]) -> Table {
    let mut table = Table::new();
    table
        .load_style(CLEAN_STYLE)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(
            headers
                        .iter()
                        .map(|h| Cell::new(*h).fg(Color::Cyan).add_attribute(Attribute::Bold))
                        .collect::<Vec<_>>()

        );
    table
}

pub fn print_kv_card(title: &str, pairs: &[(&str, String)]) {
    let mut table = new_table(&[title, ""]);

    for (key, val) in pairs {
        let val_cell = match val.to_lowercase().as_str() {
            "--" | "false" | "unplugged" | "disconnected" | "inactive" => {
                Cell::new(val).add_attribute(Attribute::Dim)
            }
            "true" | "plugged in" | "activated" | "connected" | "full" => {
                Cell::new(val).fg(Color::Green)
            }
            _=> Cell::new(val)
        };
        table.add_row(vec![Cell::new(*key).add_attribute(Attribute::Dim), val_cell]);
    }
    println!("{table}");
}

pub fn pretty_type(raw: &str) -> String {
    match raw.to_lowercase().as_str() {
        "802-11-wireless" | "wifi" => format!("{} Wi-Fi", icons::WARN),
        "802-3-ethernet" | "ethernet" => format!("{} Ethernet", icons::ETHERNET),
        "loopback" => format!("{} Loopback", icons::NETWORK),
        "wireguard" | "vpn" => format!("{} VPN", icons::SHIELD),
        "dummy" => format!("{} Dummy", icons::NETWORK),
        other => format!("{} {other}", icons::NETWORK)
    }
}

pub fn state_cells(state: &str) -> (Cell, Cell) {
    match state.to_lowercase().as_str() {
        "activated" | "connected" => (
            Cell::new(icons::ACTIVE).fg(Color::Green),
            Cell::new(state).fg(Color::Green)
        ),
        "activating" | "preparing" | "configuring" | "ip-config" => (
            Cell::new("◐").fg(Color::Yellow),
            Cell::new(state).fg(Color::Yellow)
        ),
        "deactivating" | "failed" | "unavailable" | "unmanaged" => (
            Cell::new(icons::WARN).fg(Color::Red),
            Cell::new(state).fg(Color::Red)
        ),
        _=> (
            Cell::new(icons::IDLE).add_attribute(Attribute::Dim),
            Cell::new(state).add_attribute(Attribute::Dim)
        )
    }
}

pub fn signal_cell(strength: u8) -> Cell {
    let (bars, color) = match strength {
        75..=100 => ("▂▄▆█", Color::Green),
        50..=74 => ("▂▄▆_", Color::Cyan),
        25..=49 => ("▂▄__", Color::Yellow),
        _ => ("▂___", Color::Red)
    };
    Cell::new(format!("{bars} {strength:>}%")).fg(color)
}

pub fn print_header(section: &str, subtitle: &str) {
    println!(
        "{} {} {}",
        format!("{} Network CEO", icons::NETWORK).cyan().bold(),
        "•".dimmed(),
        format!("{section} {subtitle}").dimmed()
    )
}

pub fn ok(msg: &str) { println!("{} {msg}", icons::OK.green().bold());}
pub fn warn(msg: &str) { println!("{} {msg}", icons::WARN.yellow().bold());}
pub fn err(msg: &str) { println!("{} {msg}", icons::ERR.red().bold());}