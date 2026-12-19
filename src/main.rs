#![windows_subsystem = "windows"]

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::fs;
use std::path::Path;
use std::process::Command;

slint::include_modules!();

fn start_video_or_playlist(path: &str, fullscreen: bool) {
    // Prüft die beiden Standard-Installationsorte von VLC auf Windows
    let vlc_paths = [
        "C:\\Program Files\\VideoLAN\\VLC\\vlc.exe",
        "C:\\Program Files (x86)\\VideoLAN\\VLC\\vlc.exe",
    ];

    let found_vlc = vlc_paths.iter().find(|p| Path::new(p).exists());

    if let Some(vlc) = found_vlc {
        let mut args = vec![
            path,
            "--no-video-title-show", // Blendet den Dateinamen unten nicht ein
            "--play-and-exit", // Schließt das Video am Ende automatisch -> zurück zum Menü!
            "--no-osd", // Versteckt störende On-Screen-Einblendungen
        ];
        if fullscreen {
            args.push("--fullscreen");
        }
        let _ = Command::new(vlc).args(&args).spawn();
    } else {
        // Fallback auf Windows-Standardplayer, falls VLC nicht installiert ist
        let _ = Command::new("cmd")
            .args(["/C", "start", "", path])
            .spawn();
    }
}

fn load_thumbnail(season: i32, episode: i32) -> Image {
    let jpg_path = format!("videos\\staffel{}\\folge{}.jpg", season, episode);
    let png_path = format!("videos\\staffel{}\\folge{}.png", season, episode);

    let chosen_path = if Path::new(&jpg_path).exists() {
        Some(jpg_path)
    } else if Path::new(&png_path).exists() {
        Some(png_path)
    } else {
        None
    };

    if let Some(p) = chosen_path {
        if let Ok(img) = image::open(p) {
            let rgba = img.to_rgba8();
            let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
            );
            return Image::from_rgba8(buffer);
        }
    }
    Image::default()
}

fn load_title(season: i32, episode: i32) -> String {
    let txt_path = format!("videos\\staffel{}\\titel.txt", season);
    if let Ok(content) = fs::read_to_string(txt_path) {
        let lines: Vec<&str> = content.lines().collect();
        let idx = (episode - 1) as usize;
        if idx < lines.len() && !lines[idx].trim().is_empty() {
            return lines[idx].trim().to_string();
        }
    }
    format!("Folge {}", episode)
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let ui_handle = ui.as_weak();

    ui.on_load_page(move |season, sub_page| {
        if let Some(ui) = ui_handle.upgrade() {
            let base = sub_page * 5;
            ui.set_title1(load_title(season, base + 1).into());
            ui.set_title2(load_title(season, base + 2).into());
            ui.set_title3(load_title(season, base + 3).into());
            ui.set_title4(load_title(season, base + 4).into());
            ui.set_title5(load_title(season, base + 5).into());

            ui.set_img1(load_thumbnail(season, base + 1));
            ui.set_img2(load_thumbnail(season, base + 2));
            ui.set_img3(load_thumbnail(season, base + 3));
            ui.set_img4(load_thumbnail(season, base + 4));
            ui.set_img5(load_thumbnail(season, base + 5));
        }
    });

    ui.on_play_episode(|season, episode, fullscreen| {
        let video_path = format!("videos\\staffel{}\\folge{}.mp4", season, episode);
        start_video_or_playlist(&video_path, fullscreen);
    });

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

    // Beendet das Programm sauber über den "Beenden"-Button
    ui.on_quit_app(|| {
        std::process::exit(0);
    });

    ui.run()
}

