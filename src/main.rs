#![windows_subsystem = "windows"]

use std::process::Command;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;

    ui.on_play_episode(|episode_number| {
        let video_path = format!("videos\\folge{}.mp4", episode_number);
        let _ = Command::new("cmd")
            .args(["/C", "start", "", &video_path])
            .spawn();
    });

    ui.run()
}
