#![windows_subsystem = "windows"]

use std::fs;
use std::process::Command;

slint::include_modules!();

fn start_video_or_playlist(path: &str, fullscreen: bool) {
    if fullscreen {
        let vlc_result = Command::new("C:\\Program Files\\VideoLAN\\VLC\\vlc.exe")
            .args([path, "--fullscreen"])
            .spawn();

        if vlc_result.is_err() {
            let _ = Command::new("cmd")
                .args(["/C", "start", "", path])
                .spawn();
        }
    } else {
        let _ = Command::new("cmd")
            .args(["/C", "start", "", path])
            .spawn();
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;

    // Einzelne Folge abspielen
    ui.on_play_episode(|season, episode, fullscreen| {
        let video_path = format!("videos\\staffel{}\\folge{}.mp4", season, episode);
        start_video_or_playlist(&video_path, fullscreen);
    });

    // Alle Folgen der Staffel hintereinander abspielen (erstellt eine .m3u Playlist)
    ui.on_play_all(|season, max_eps, fullscreen| {
        let mut playlist = String::from("#EXTM3U\n");
        for ep in 1..=max_eps {
            playlist.push_str(&format!("videos\\staffel{}\\folge{}.mp4\n", season, ep));
        }

        let playlist_path = format!("staffel{}_alle.m3u", season);
        if fs::write(&playlist_path, playlist).is_ok() {
            start_video_or_playlist(&playlist_path, fullscreen);
        }
    });

    ui.run()
}
