#![windows_subsystem = "windows"]

use rand::seq::SliceRandom;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;

slint::include_modules!();

struct CharacterEntry {
    name: &'static str,
    origin: &'static str,
    role: &'static str,
    bio: &'static str,
}

const DEFAULT_CHARACTERS: &[CharacterEntry] = &[
    CharacterEntry {
        name: "Minion Pig",
        origin: "Piggy Island (Pig City)",
        role: "Allrounder, Bauarbeiter & Erfinder",
        bio: "Die grünen Schweine sind die Hauptfiguren in Piggy Tales. Sie sind neugierig, tollpatschig und schaffen es, aus den einfachsten Dingen wie einem Trampolin oder einer Kiste ein riesiges Chaos zu veranstalten.",
    },
    CharacterEntry {
        name: "Chef Pig (Chefschwein)",
        origin: "Piggy Island (Königliche Küche)",
        role: "Königlicher Koch & heimlicher Intrigant",
        bio: "Erkennbar an seiner hohen Kochmütze und dem gezwirbelten Schnurrbart. Er kocht für King Pig, schmiedet aber in Angry Birds Toons oft eigene Pläne, um selbst an die Macht oder an die Eier zu kommen.",
    },
    CharacterEntry {
        name: "Foreman Pig (Vorarbeiter)",
        origin: "Piggy Island (Baustelle)",
        role: "Bauleiter & Anführer der Arbeiter-Schweine",
        bio: "Mit seinem orangen Schnurrbart und dem Bauhelm kommandiert er die Schweine auf der Baustelle herum. Meistens gehen seine eigenen Baupläne aber als Erstes schief.",
    },
    CharacterEntry {
        name: "King Pig (König Schwein)",
        origin: "Piggy Island (Schloss)",
        role: "Herrscher der Schweine",
        bio: "King Pig trägt eine goldene Krone, liebt Kuchen über alles und will um jeden Preis die Eier der Vögel stehlen – überlässt die ganze Arbeit aber lieber seinen Untertanen.",
    },
    CharacterEntry {
        name: "Red",
        origin: "Bird Island / Piggy Island",
        role: "Anführer & Beschützer der Eier",
        bio: "Red ist der mutige, aber leicht reizbare Anführer der Angry Birds. Niemand beschützt das Nest so entschlossen wie er, wenn die Schweine wieder einen neuen Plan aushecken.",
    },
    CharacterEntry {
        name: "Chuck",
        origin: "Bird Island / Piggy Island",
        role: "Geschwindigkeits-Experte",
        bio: "Der gelbe, dreieckige Vogel ist extrem schnell, redet ohne Punkt und Komma und handelt oft schneller, als er nachdenken kann.",
    },
    CharacterEntry {
        name: "Bomb",
        origin: "Bird Island / Piggy Island",
        role: "Sprengmeister & ruhiger Riese",
        bio: "Bomb ist eigentlich ein total entspannter und freundlicher Vogel – aber wenn er sich erschreckt oder wütend wird, explodiert er mit gewaltiger Wucht.",
    },
    CharacterEntry {
        name: "Stella",
        origin: "Golden Island",
        role: "Abenteurerin & Seifenblasen-Künstlerin",
        bio: "Die pinke Vogeldame hat ihren eigenen Kopf, liebt Abenteuer auf Golden Island und nutzt ihre Seifenblasen-Fähigkeit, um Dinge schweben zu lassen.",
    },
];

fn get_folder_for_category(cat: i32) -> &'static str {
    match cat {
        1 => "videos/staffel1",
        2 => "videos/staffel2",
        3 => "videos/staffel3",
        4 => "videos/staffel4",
        11 => "videos/toons_staffel1",
        12 => "videos/toons_staffel2",
        13 => "videos/toons_staffel3",
        14 => "videos/stella_staffel1",
        15 => "videos/stella_staffel2",
        16 => "videos/blues",
        20 => "videos/extras",
        30 => "videos/filme",
        40 => "jukebox",
        50 => "spiele",
        _ => "videos/staffel1",
    }
}

fn get_prefix_for_category(cat: i32) -> &'static str {
    match cat {
        30 => "film",
        40 => "lied",
        50 => "spiel",
        _ => "folge",
    }
}

fn collect_bg_music_tracks() -> Vec<PathBuf> {
    let mut tracks = Vec::new();
    if Path::new("musik.mp3").exists() {
        tracks.push(PathBuf::from("musik.mp3"));
    }
    if let Ok(entries) = fs::read_dir("musik") {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension() {
                    if ext.eq_ignore_ascii_case("mp3") {
                        tracks.push(path);
                    }
                }
            }
        }
    }
    tracks
}

fn start_track_at_index(
    tracks: &[PathBuf],
    index: Option<usize>,
    volume_percent: i32,
    stream_handle: &OutputStreamHandle,
    music_sink: &Arc<Mutex<Option<Sink>>>,
) -> String {
    if let Ok(mut guard) = music_sink.lock() {
        if let Some(old_sink) = guard.take() {
            old_sink.stop();
        }
    }

    if let Some(idx) = index {
        if let Some(path) = tracks.get(idx) {
            if let Ok(file) = File::open(path) {
                if let Ok(source) = Decoder::new(BufReader::new(file)) {
                    if let Ok(sink) = Sink::try_new(stream_handle) {
                        sink.set_volume((volume_percent as f32) / 100.0);
                        sink.append(source.repeat_infinite());
                        *music_sink.lock().unwrap() = Some(sink);
                        return path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("Unbekannt")
                            .to_string();
                    }
                }
            }
        }
    }
    "Aus".to_string()
}

fn play_jukebox_song(
    num: i32,
    volume_percent: i32,
    loop_on: bool,
    stream_handle: &OutputStreamHandle,
    bg_sink: &Arc<Mutex<Option<Sink>>>,
    jb_sink: &Arc<Mutex<Option<Sink>>>,
) -> Option<String> {
    if let Ok(guard) = bg_sink.lock() {
        if let Some(sink) = guard.as_ref() {
            sink.pause();
        }
    }
    if let Ok(mut guard) = jb_sink.lock() {
        if let Some(old) = guard.take() {
            old.stop();
        }
    }

    let mp3_path = format!("jukebox/lied{}.mp3", num);
    if let Ok(file) = File::open(&mp3_path) {
        if let Ok(source) = Decoder::new(BufReader::new(file)) {
            if let Ok(sink) = Sink::try_new(stream_handle) {
                sink.set_volume((volume_percent as f32) / 100.0);
                if loop_on {
                    sink.append(source.repeat_infinite());
                } else {
                    sink.append(source);
                }
                *jb_sink.lock().unwrap() = Some(sink);
                return Some(load_title(40, num));
            }
        }
    }
    None
}

fn start_video_or_playlist(
    path: &str,
    fullscreen: bool,
    video_vol_percent: i32,
    bg_sink: &Arc<Mutex<Option<Sink>>>,
    jb_sink: &Arc<Mutex<Option<Sink>>>,
) {
    if let Ok(guard) = bg_sink.lock() {
        if let Some(sink) = guard.as_ref() {
            sink.pause();
        }
    }
    if let Ok(guard) = jb_sink.lock() {
        if let Some(sink) = guard.as_ref() {
            sink.pause();
        }
    }

    let vlc_paths = [
        "C:/Program Files/VideoLAN/VLC/vlc.exe",
        "C:/Program Files (x86)/VideoLAN/VLC/vlc.exe",
    ];

    let found_vlc = vlc_paths.iter().find(|p| Path::new(p).exists());

    if let Some(vlc) = found_vlc {
        let gain_arg = format!("--gain={:.2}", (video_vol_percent as f32) / 100.0);
        let mut args = vec![
            path.to_string(),
            "--no-video-title-show".to_string(),
            "--play-and-exit".to_string(),
            "--no-osd".to_string(),
            gain_arg,
        ];
        if fullscreen {
            args.push("--fullscreen".to_string());
        }

        if let Ok(mut child) = Command::new(vlc).args(&args).spawn() {
            let sink_resume = Arc::clone(bg_sink);
            thread::spawn(move || {
                let _ = child.wait();
                if let Ok(guard) = sink_resume.lock() {
                    if let Some(sink) = guard.as_ref() {
                        sink.play();
                    }
                }
            });
        }
    } else {
        let _ = Command::new("cmd")
            .args(["/C", "start", "", path])
            .spawn();
    }
}

fn load_image_from_paths(jpg_path: &str, png_path: &str) -> Image {
    let chosen_path = if Path::new(jpg_path).exists() {
        Some(jpg_path)
    } else if Path::new(png_path).exists() {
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

fn load_thumbnail(cat: i32, num: i32) -> Image {
    let folder = get_folder_for_category(cat);
    let prefix = get_prefix_for_category(cat);
    let jpg_path = format!("{}/{}{}.jpg", folder, prefix, num);
    let png_path = format!("{}/{}{}.png", folder, prefix, num);
    load_image_from_paths(&jpg_path, &png_path)
}

fn load_title(cat: i32, num: i32) -> String {
    let folder = get_folder_for_category(cat);
    let txt_path = format!("{}/titel.txt", folder);
    if let Ok(content) = fs::read_to_string(txt_path) {
        let lines: Vec<&str> = content.lines().collect();
        let idx = (num - 1) as usize;
        if idx < lines.len() && !lines[idx].trim().is_empty() {
            return lines[idx].trim().to_string();
        }
    }
    match cat {
        30 => format!("Angry Birds Film {}", num),
        40 => format!("Lied {}", num),
50 => format!("Spiel {}", num),
_ => format!("Folge {}", num),
}
}
fn main() -> Result<(), slint::PlatformError> {
let ui = MainWindow::new()?;
let (_stream, stream_handle) = OutputStream::try_default().unwrap();
let stream_handle = Arc::new(stream_handle);
let bg_music_sink: Arc<Mutex<Option<Sink>>> = Arc::new(Mutex::new(None));
    let jukebox_sink: Arc<Mutex<Option<Sink>>> = Arc::new(Mutex::new(None));
    let current_jb_num: Arc<Mutex<Option<i32>>> = Arc::new(Mutex::new(None));

    let bg_tracks = Arc::new(collect_bg_music_tracks());
    let current_track_idx: Arc<Mutex<Option<usize>>> =
Arc::new(Mutex::new(if bg_tracks.is_empty() { None } else { Some(0) }));
let initial_name = start_track_at_index(
&bg_tracks,
*current_track_idx.lock().unwrap(),
100,
&stream_handle,
&bg_music_sink,
);
ui.set_current_track_name(initial_name.into());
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
let ui_char = ui.as_weak();
ui.on_load_character(move |idx| {
if let Some(ui) = ui_char.upgrade() {
let i = idx as usize;
let num = i + 1;
let img = load_image_from_paths(
&format!("lexikon/char{}.jpg", num),
&format!("lexikon/char{}.png", num),
);
ui.set_char_img(img);
let custom_txt = format!("lexikon/char{}.txt", num);
if let Ok(content) = fs::read_to_string(custom_txt) {
let lines: Vec<&str> = content.lines().collect();
if lines.len() >= 4 {
ui.set_char_name(lines[0].into());
ui.set_char_origin(lines[1].into());
ui.set_char_role(lines[2].into());
ui.set_char_bio(lines[3..].join("\n").into());
return;
}
}
if let Some(c) = DEFAULT_CHARACTERS.get(i) {
ui.set_char_name(c.name.into());
ui.set_char_origin(c.origin.into());
ui.set_char_role(c.role.into());
ui.set_char_bio(c.bio.into());
}
}
});
// Klick auf eine Kachel: Video abspielen, Lied in der Musikbox starten ODER Spiel starten
let bg_sel = Arc::clone(&bg_music_sink);
let jb_sel = Arc::clone(&jukebox_sink);
let jb_num_sel = Arc::clone(&current_jb_num);
let sh_sel = Arc::clone(&stream_handle);
let ui_sel = ui.as_weak();
ui.on_select_tile(move |cat, num, fullscreen, video_vol| {
if cat == 40 {
// Musikbox: Lied abspielen
let (vol, loop_on) = ui_sel
.upgrade()
.map(|u| (u.get_menu_volume(), u.get_jukebox_loop()))
.unwrap_or((100, false));
if let Some(title) = play_jukebox_song(num, vol, loop_on, &sh_sel, &bg_sel, &jb_sel) {
*jb_num_sel.lock().unwrap() = Some(num);
if let Some(u) = ui_sel.upgrade() {
u.set_jukebox_now_playing(title.into());
u.set_jukebox_is_playing(true);
}
}
} else if cat == 50 {
// Spiele-Launcher: spielX.lnk, spielX.exe oder spielX.bat starten
if let Ok(guard) = bg_sel.lock() {
if let Some(sink) = guard.as_ref() {
sink.pause();
}
}
if let Ok(guard) = jb_sel.lock() {
if let Some(sink) = guard.as_ref() {
sink.pause();
}
}
if let Some(u) = ui_sel.upgrade() {
u.set_jukebox_is_playing(false);
}
let extensions = ["lnk", "exe", "bat"];
for ext in extensions {
let game_path = format!("spiele/spiel{}.{}", num, ext);
if Path::new(&game_path).exists() {
let _ = Command::new("cmd")
.args(["/C", "start", "", &game_path])
.spawn();
break;
}
}
} else {
// Serien, Kinofilme oder Extras im VLC-Player starten
let folder = get_folder_for_category(cat);
let prefix = get_prefix_for_category(cat);
let video_path = format!("{}/{}{}.mp4", folder, prefix, num);
start_video_or_playlist(&video_path, fullscreen, video_vol, &bg_sel, &jb_sel);
}
});
// Musikbox Play/Pause
let jb_pause = Arc::clone(&jukebox_sink);
let ui_jb_pause = ui.as_weak();
ui.on_jukebox_toggle_pause(move || {
if let Ok(guard) = jb_pause.lock() {
if let Some(sink) = guard.as_ref() {
if sink.is_paused() {
sink.play();
if let Some(u) = ui_jb_pause.upgrade() {
u.set_jukebox_is_playing(true);
}
} else {
sink.pause();
if let Some(u) = ui_jb_pause.upgrade() {
u.set_jukebox_is_playing(false);
}
}
}
}
});
// Musikbox Stopp (setzt Hintergrundmusik wieder fort)
let jb_stop = Arc::clone(&jukebox_sink);
let bg_resume = Arc::clone(&bg_music_sink);
let ui_jb_stop = ui.as_weak();
ui.on_jukebox_stop(move || {
if let Ok(mut guard) = jb_stop.lock() {
if let Some(s) = guard.take() {
s.stop();
}
}
if let Some(u) = ui_jb_stop.upgrade() {
u.set_jukebox_is_playing(false);
u.set_jukebox_now_playing("Gestoppt".into());
}
if let Ok(guard) = bg_resume.lock() {
if let Some(sink) = guard.as_ref() {
sink.play();
}
}
});
// Musikbox Loop umschalten
let bg_loop = Arc::clone(&bg_music_sink);
let jb_loop = Arc::clone(&jukebox_sink);
let jb_num_loop = Arc::clone(&current_jb_num);
let sh_loop = Arc::clone(&stream_handle);
let ui_jb_loop = ui.as_weak();
ui.on_jukebox_toggle_loop(move |loop_on| {
if let Some(num) = *jb_num_loop.lock().unwrap() {
let vol = ui_jb_loop.upgrade().map(|u| u.get_menu_volume()).unwrap_or(100);
if let Some(title) = play_jukebox_song(num, vol, loop_on, &sh_loop, &bg_loop, &jb_loop) {
if let Some(u) = ui_jb_loop.upgrade() {
u.set_jukebox_now_playing(title.into());
u.set_jukebox_is_playing(true);
}
}
}
});
// PLAY ALL für Serien/Filme/Extras
let bg_all = Arc::clone(&bg_music_sink);
let jb_all = Arc::clone(&jukebox_sink);
ui.on_play_all(move |cat, max_eps, fullscreen, video_vol| {
let folder = get_folder_for_category(cat);
let prefix = get_prefix_for_category(cat);
let current_dir = std::env::current_dir().unwrap_or_default();
let mut playlist = String::from("#EXTM3U\n");
for ep in 1..=max_eps {
let full_video_path = current_dir.join(folder).join(format!("{}{}.mp4", prefix, ep));
if full_video_path.exists() {
playlist.push_str(&format!("{}\n", full_video_path.display()));
}
}
let temp_playlist = std::env::temp_dir().join(format!("dvd_playlist_{}.m3u", cat));
if fs::write(&temp_playlist, playlist).is_ok() {
if let Some(p_str) = temp_playlist.to_str() {
start_video_or_playlist(p_str, fullscreen, video_vol, &bg_all, &jb_all);
}
}
});
// Zufalls-Folge
let bg_rnd = Arc::clone(&bg_music_sink);
let jb_rnd = Arc::clone(&jukebox_sink);
ui.on_play_random(move |fullscreen, video_vol| {
let all_cats = vec![1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 20];
let mut available_videos = Vec::new();
for cat in all_cats {
let folder = get_folder_for_category(cat);
for ep in 1..=70 {
let p = format!("{}/folge{}.mp4", folder, ep);
if Path::new(&p).exists() {
available_videos.push(p);
}
}
}
if let Some(chosen) = available_videos.choose(&mut rand::thread_rng()) {
start_video_or_playlist(chosen, fullscreen, video_vol, &bg_rnd, &jb_rnd);
}
});
// Hintergrundmusik wechseln
let tracks_clone = Arc::clone(&bg_tracks);
let idx_clone = Arc::clone(&current_track_idx);
let sink_next = Arc::clone(&bg_music_sink);
let sh_bg = Arc::clone(&stream_handle);
let ui_music = ui.as_weak();
ui.on_next_track(move || {
if tracks_clone.is_empty() {
return;
}
let mut idx_guard = idx_clone.lock().unwrap();
let next_idx = match *idx_guard {
None => Some(0),
Some(i) if i + 1 < tracks_clone.len() => Some(i + 1),
Some(_) => None,
};
*idx_guard = next_idx;
let vol = ui_music
.upgrade()
.map(|u| u.get_menu_volume())
.unwrap_or(100);
let new_name =
start_track_at_index(&tracks_clone, next_idx, vol, &sh_bg, &sink_next);
if let Some(u) = ui_music.upgrade() {
u.set_current_track_name(new_name.into());
}
});
// Lautstärke für Hintergrundmusik und Musikbox regeln
let sink_vol = Arc::clone(&bg_music_sink);
let jb_vol = Arc::clone(&jukebox_sink);
ui.on_change_menu_volume(move |new_vol| {
let v = (new_vol as f32) / 100.0;
if let Ok(guard) = sink_vol.lock() {
if let Some(sink) = guard.as_ref() {
sink.set_volume(v);
}
}
if let Ok(guard) = jb_vol.lock() {
if let Some(sink) = guard.as_ref() {
sink.set_volume(v);
}
}
});
ui.on_quit_app(|| {
std::process::exit(0);
});
ui.run()
}
