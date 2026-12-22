#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use homepod_for_windows::logging;
use homepod_for_windows::ui::app::HomePodApp;

/// Procedurally generates a crisp 64x64 RGBA icon for the window and system tray
/// so the binary has zero external asset dependencies.
fn generate_app_icon() -> (Vec<u8>, u32, u32) {
    let size = 64u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let center = (size as f32 - 1.0) / 2.0;
    let r_outer = size as f32 * 0.45;
    let r_top = size as f32 * 0.20;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let d = (dx * dx + dy * dy).sqrt();
            let idx = ((y * size + x) * 4) as usize;
            if d <= r_outer {
                let t = y as f32 / size as f32;
                let base = (34.0 + 22.0 * (1.0 - t)) as u8;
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
    let (icon_rgba, icon_w, icon_h) = generate_app_icon();
    let start_minimized = std::env::args().any(|a| a == "--minimized");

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
        Box::new(move |cc| Ok(Box::new(HomePodApp::new(cc, icon_rgba, icon_w, icon_h)))),
    )
}
