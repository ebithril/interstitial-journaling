use chrono::Local;
use eframe::egui;
use std::fs::OpenOptions;
use std::io::Write;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("journal-launcher")
            .with_decorations(false) // Frameless
            .with_inner_size([500.0, 50.0])
            .with_always_on_top()
            .with_window_level(egui::WindowLevel::AlwaysOnTop),
        ..Default::default()
    };

    let mut input_text = String::new();

    eframe::run_simple_native("Journal Launcher", options, move |ctx, _frame| {
        // Auto-focus the input on launch
        ctx.memory_mut(|mem| mem.request_focus(egui::Id::new("journal_input")));

        egui::CentralPanel::default().show(ctx, |ui| {
            let response = ui.add(
                egui::TextEdit::singleline(&mut input_text)
                    .hint_text("What's happening?")
                    .desired_width(f32::INFINITY)
                    .id(egui::Id::new("journal_input")),
            );

            // Logic: Press Enter to save and exit, Escape to just exit
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                save_entry(&input_text);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    })
}

use std::fs;

fn save_entry(text: &str) {
    if text.trim().is_empty() {
        return;
    }

    // 1. Get the home directory (~ on Linux, C:\Users\Name on Windows)
    let mut path = dirs::home_dir().expect("Could not find home directory");

    // 2. Append your desired folder name
    path.push("journaling");

    // 3. Create the directory if it doesn't exist
    if !path.exists() {
        fs::create_dir_all(&path).expect("Could not create journaling directory");
    }

    // 4. Create the filename based on the date
    let now = Local::now();
    let filename = format!("{}.md", now.format("%Y-%m-%d"));
    path.push(filename);

    let timestamp = now.format("%H:%M").to_string();

    // 5. Open and append
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();

    writeln!(file, "- [{}] {}", timestamp, text).unwrap();
}
