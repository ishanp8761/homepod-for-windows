#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use homepod_for_windows::cli::CliOptions;
use homepod_for_windows::config::AppConfig;
use homepod_for_windows::i18n::Language;
use homepod_for_windows::logging;
use homepod_for_windows::ui::app::HomePodApp;

/// Procedurally generates a crisp 64x64 RGBA icon for the window and system tray
/// so the binary has zero external asset dependencies.
fn generate_app_icon() -> (Vec<u8>, u32, u32) {
    let size = 64u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let center = (size as f32 - 1.0) / 2.0;
    let r_outer = size as f32 * 0.45;
    let r_outer_sq = r_outer * r_outer;
    let r_top = size as f32 * 0.20;
    let inv_size = 1.0 / size as f32;

    for y in 0..size {
        let dy = y as f32 - center;
        let dy_sq = dy * dy;
        let base = (34.0 + 22.0 * (1.0 - y as f32 * inv_size)) as u8;
        for x in 0..size {
            let dx = x as f32 - center;
            let d_sq = dx * dx + dy_sq;
            if d_sq <= r_outer_sq {
                let d = d_sq.sqrt();
                let idx = ((y * size + x) * 4) as usize;
                if d <= r_top {
                    let ring_t = d / r_top;
                    rgba[idx] = (92.0 + 120.0 * (1.0 - ring_t)) as u8;
                    rgba[idx + 1] = (148.0 + 90.0 * (1.0 - ring_t)) as u8;
                    rgba[idx + 2] = 255;
                    rgba[idx + 3] = 255;
                } else {
                    let mesh = if (x + y) % 4 == 0 { 6 } else { 0 };
                    let c = base.saturating_add(mesh);
                    rgba[idx] = c;
                    rgba[idx + 1] = c.saturating_add(2);
                    rgba[idx + 2] = c.saturating_add(6);
                    rgba[idx + 3] = 255;
                }
            }
        }
    }
    (rgba, size, size)
}

fn main() -> eframe::Result<()> {
    logging::init_tracing();
    let cli = match CliOptions::parse(std::env::args()) {
        Ok(opts) => opts,
        Err(err) => {
            eprintln!("Error: {err}\n\n{}", CliOptions::usage());
            logging::record_event("WARN", format!("Ignored invalid CLI arguments: {err}"));
            CliOptions::default()
        }
    };

    if cli.show_help {
        println!("{}", CliOptions::usage());
        return Ok(());
    }

    if let Some(ref lang_code) = cli.language {
        if let Some(code) = Language::from_code(lang_code) {
            let mut cfg = AppConfig::load();
            if cfg.language != code {
                cfg.language = code;
                let _ = cfg.save();
            }
        }
    }

    let (icon_rgba, icon_w, icon_h) = generate_app_icon();
    let start_minimized = cli.starts_minimized();
    let initial_connect = cli.connect;

    let viewport = egui::ViewportBuilder::default()
        .with_title("HomePod for Windows")
        .with_inner_size([640.0, 560.0])
        .with_min_inner_size([520.0, 440.0])
        .with_visible(!start_minimized)
        .with_icon(egui::IconData {
            rgba: icon_rgba.clone(),
            width: icon_w,
            height: icon_h,
        });

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "HomePod for Windows",
        options,
        Box::new(move |cc| {
            Ok(Box::new(HomePodApp::new_with_connect(
                cc,
                icon_rgba,
                icon_w,
                icon_h,
                initial_connect,
            )))
        }),
    )
}
