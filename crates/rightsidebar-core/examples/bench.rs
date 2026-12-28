use std::time::Instant;

use rightsidebar_core::adblock::AdBlockEngine;
use rightsidebar_core::config::SidebarConfig;
use rightsidebar_core::vault::parse_password_csv;

fn main() {
    let engine = AdBlockEngine::new();
    let urls = [
        "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
        "https://rr1.googlevideo.com/videoplayback?id=123",
        "https://github.com/vupham2k7/RightSidebar",
        "https://www.youtube.com/api/stats/ads?ns=yt",
        "https://cdn.example.com/assets/app.js",
    ];

    let start = Instant::now();
    let mut blocked = 0u64;
    for i in 0..100_000 {
        if engine.should_block(urls[i % urls.len()], "https://www.youtube.com", true, &[]) {
            blocked += 1;
        }
    }
    let adblock_ms = start.elapsed().as_secs_f64() * 1000.0;

    let mut csv = String::from("name,url,username,password,note\n");
    for i in 0..5_000 {
        csv.push_str(&format!(
            "Site{i},https://site{i}.example.com/login,user{i}@example.com,pass{i},note{i}\n"
        ));
    }
    let csv_start = Instant::now();
    let entries = parse_password_csv(&csv);
    let csv_ms = csv_start.elapsed().as_secs_f64() * 1000.0;

    let cfg = SidebarConfig::default();
    let cfg_start = Instant::now();
    let mut bytes = 0usize;
    for _ in 0..1_000 {
        bytes += cfg.export_json().expect("json").len();
    }
    let cfg_ms = cfg_start.elapsed().as_secs_f64() * 1000.0;

    println!(
        "adblock_100k_ms={adblock_ms:.3} blocked={blocked} csv_5k_ms={csv_ms:.3} entries={} cfg_1k_ms={cfg_ms:.3} bytes={bytes}",
        entries.len()
    );
}
