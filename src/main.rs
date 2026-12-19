#![windows_subsystem = "windows"]

use std::process::Command;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;

    ui.on_play_episode(|season, episode, fullscreen| {
        // Sucht z. B. nach: videos\staffel1\folge1.mp4
        let video_path = format!("videos\\staffel{}\\folge{}.mp4", season, episode);

        if fullscreen {
            // Versucht zuerst VLC im Vollbild zu starten; falls nicht vorhanden, nutzt es Windows Standard
            let vlc_result = Command::new("C:\\Program Files\\VideoLAN\\VLC\\vlc.exe")
                .args([&video_path, "--fullscreen"])
                .spawn();

            if vlc_result.is_err() {
                let _ = Command::new("cmd")
                    .args(["/C", "start", "", &video_path])
                    .spawn();
            }
        } else {
            let _ = Command::new("cmd")
                .args(["/C", "start", "", &video_path])
                .spawn();
        }
    });

    ui.run()
}
