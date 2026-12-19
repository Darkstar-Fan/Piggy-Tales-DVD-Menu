#![windows_subsystem = "windows"]

use rand::seq::SliceRandom;
use rodio::{Decoder, OutputStream, Sink, Source};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

slint::include_modules!();

fn get_folder_for_category(cat: i32) -> &'static str {
    match cat {
        1 => "videos\\staffel1",
        2 => "videos\\staffel2",
        3 => "videos\\staffel3",
        4 => "videos\\staffel4",
        11 => "videos\\toons_staffel1",
        12 => "videos\\toons_staffel2",
        13 => "videos\\toons_staffel3",
        20 => "videos\\extras",
        _ => "videos\\staffel1",
    }
}

fn start_video_or_playlist(path: &str, fullscreen: bool, music_sink: &Arc<Mutex<Option<Sink>>>) {
    if let Ok(guard) = music_sink.lock() {
        if let Some(sink) = guard.as_ref() {
            sink.pause();
        }
    }

    let vlc_paths = [
        "C:\\Program Files\\VideoLAN\\VLC\\vlc.exe",
        "C:\\Program Files (x86)\\VideoLAN\\VLC\\vlc.exe",
    ];

    let found_vlc = vlc_paths.iter().find(|p| Path::new(p).exists());

    if let Some(vlc) = found_vlc {
        let mut args = vec![
            path,
            "--no-video-title-show",
            "--play-and-exit",
            "--no-osd",
        ];
        if fullscreen {
            args.push("--fullscreen");
        }
        let _ = Command::new(vlc).args(&args).spawn();
    } else {
        let _ = Command::new("cmd")
            .args(["/C", "start", "", path])
            .spawn();
    }
}

fn load_thumbnail(cat: i32, episode: i32) -> Image {
    let folder = get_folder_for_category(cat);
    let jpg_path = format!("{}\\folge{}.jpg", folder, episode);
    let png_path = format!("{}\\folge{}.png", folder, episode);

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

fn load_title(cat: i32, episode: i32) -> String {
    let folder = get_folder_for_category(cat);
    let txt_path = format!("{}\\titel.txt", folder);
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

    let (_stream, stream_handle) = OutputStream::try_default().unwrap();
    let music_sink: Arc<Mutex<Option<Sink>>> = Arc::new(Mutex::new(None));

    if Path::new("musik.mp3").exists() {
        if let Ok(file) = File::open("musik.mp3") {
            if let Ok(source) = Decoder::new(BufReader::new(file)) {
                if let Ok(sink) = Sink::try_new(&stream_handle) {
                    sink.append(source.repeat_infinite());
                    *music_sink.lock().unwrap() = Some(sink);
                }
            }
        }
    }

    let ui_handle = ui.as_weak();
    ui.on_load_page(move |cat, sub_page| {
        if let Some(ui) = ui_handle.upgrade() {
            let base = sub_page * 5;

            ui.set_title1(load_title(cat, base + 1).into());
            ui.set_title2(load_title(cat, base + 2).into());
            ui.set_title3(load_title(cat, base + 3).into());
            ui.set_title4(load_title(cat, base + 4).into());
            ui.set_title5(load_title(cat, base + 5).into());

            ui.set_img1(load_thumbnail(cat, base + 1));
            ui.set_img2(load_thumbnail(cat, base + 2));
            ui.set_img3(load_thumbnail(cat, base + 3));
            ui.set_img4(load_thumbnail(cat, base + 4));
            ui.set_img5(load_thumbnail(cat, base + 5));
        }
    });

    let sink_ep = Arc::clone(&music_sink);
    ui.on_play_episode(move |cat, episode, fullscreen| {
        let folder = get_folder_for_category(cat);
        let video_path = format!("{}\\folge{}.mp4", folder, episode);
        start_video_or_playlist(&video_path, fullscreen, &sink_ep);
    });

    let sink_all = Arc::clone(&music_sink);
    ui.on_play_all(move |cat, max_eps, fullscreen| {
        let folder = get_folder_for_category(cat);
        let current_dir = std::env::current_dir().unwrap_or_default();
        let mut playlist = String::from("#EXTM3U\n");
        for ep in 1..=max_eps {
            let full_video_path = current_dir.join(folder).join(format!("folge{}.mp4", ep));
            if full_video_path.exists() {
                playlist.push_str(&format!("{}\n", full_video_path.display()));
            }
        }

        let temp_playlist = std::env::temp_dir().join(format!("dvd_playlist_{}.m3u", cat));
        if fs::write(&temp_playlist, playlist).is_ok() {
            if let Some(p_str) = temp_playlist.to_str() {
                start_video_or_playlist(p_str, fullscreen, &sink_all);
            }
        }
    });

    let sink_rnd = Arc::clone(&music_sink);
    ui.on_play_random(move |fullscreen| {
        let all_cats = vec![1, 2, 3, 4, 11, 12, 13, 20];
        let mut available_videos = Vec::new();
        for cat in all_cats {
            let folder = get_folder_for_category(cat);
            for ep in 1..=52 {
                let p = format!("{}\\folge{}.mp4", folder, ep);
                if Path::new(&p).exists() {
                    available_videos.push(p);
                }
            }
        }
        if let Some(chosen) = available_videos.choose(&mut rand::thread_rng()) {
            start_video_or_playlist(chosen, fullscreen, &sink_rnd);
        }
    });

    let sink_toggle = Arc::clone(&music_sink);
    ui.on_toggle_music(move |enabled| {
        if let Ok(guard) = sink_toggle.lock() {
            if let Some(sink) = guard.as_ref() {
                if enabled {
                    sink.play();
                } else {
                    sink.pause();
                }
            }
        }
    });

    ui.on_quit_app(|| {
        std::process::exit(0);
    });

    ui.run()
}
