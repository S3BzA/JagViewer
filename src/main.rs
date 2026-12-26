//! JagViewer. Jaguar Mk 1 3.4 litre: every main part in 3D, what it joins, and how it is wired.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod camera;
mod mesh;
mod model;
mod parts;
mod render;
mod script;
mod sculpt;
mod settings;
mod store;
#[cfg(test)]
mod tests;
mod theme;

use eframe::egui;

fn main() -> eframe::Result {
    let mut launch = app::Launch::default();
    let mut size = [1440., 900.];
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut next = || args.next();
        match a.as_str() {
            "--script" | "--shot" => {
                let text = next().unwrap_or_default();
                match script::Script::parse(&if a == "--shot" { format!("shot {text}") } else { text }) {
                    Ok(s) => launch.script = s,
                    Err(e) => {
                        eprintln!("--script: {e}");
                        std::process::exit(2);
                    }
                }
            }
            "--select" => launch.select = next(),
            "--circuit" => launch.circuit = next(),
            "--search" => launch.search = next(),
            "--view" => launch.view = next(),
            "--tab" => launch.tab = next(),
            "--display" => launch.display = next(),
            "--colour" => launch.colour = next(),
            "--hide" => launch.hide = next().unwrap_or_default().split(',').map(String::from).collect(),
            "--size" => {
                if let Some((w, h)) = next().as_deref().and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))) {
                    size = [w, h];
                }
            }
            "--isolate" => launch.isolate = true,
            "--focus" => launch.focus = true,
            "--wires" => launch.wires = true,
            other => eprintln!("Unknown option {other}"),
        }
    }
    // Larger text gets a larger window to go with it.
    let zoom = settings::Settings::load(&settings::Settings::file()).0.size as f32 / 100.;
    let size = size.map(|v| v * zoom);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("JagViewer").with_inner_size(size).with_min_inner_size([940. * zoom, 600.]).with_icon(icon()),
        depth_buffer: 24,
        centered: true,
        ..Default::default()
    };
    eframe::run_native("jagviewer", options, Box::new(|cc| Ok(Box::new(app::App::new(cc, launch)))))
}

/// A wire wheel, drawn rather than loaded.
fn icon() -> egui::IconData {
    const N: usize = 64;
    let mut rgba = Vec::with_capacity(N * N * 4);
    for i in 0..N * N {
        let (x, y) = ((i % N) as f32 - 31.5, (i / N) as f32 - 31.5);
        let r = x.hypot(y);
        // Twelve spokes: distance from the nearest one, in pixels.
        let step = std::f32::consts::TAU / 12.;
        let a = y.atan2(x).rem_euclid(step);
        let spoke = a.min(step - a) * r < 1.1 && r < 22.;
        let (c, alpha) = match r {
            r if r > 31. => ([0, 0, 0], 0),
            r if r > 24. => ([40, 50, 46], 255),
            r if r > 20.5 || r < 6. || spoke => ([232, 194, 90], 255),
            _ => ([16, 22, 20], 255),
        };
        rgba.extend([c[0], c[1], c[2], alpha]);
    }
    egui::IconData { rgba, width: N as u32, height: N as u32 }
}
