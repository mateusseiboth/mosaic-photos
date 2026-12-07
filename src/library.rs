//! The photo library: images and videos under ~/Pictures, grouped into
//! albums by folder, favourites, thumbnails, and the few changes the app
//! makes (favourite, delete to the trash, rotate).

use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;

const IMAGE_EXT: &[&str] = &["jpg", "jpeg", "png", "webp", "gif", "bmp"];
const VIDEO_EXT: &[&str] = &["mp4", "mkv", "webm", "mov", "avi", "3gp"];

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Media {
    pub path: String,
    pub name: String,
    /// Album (folder) display name.
    pub album: String,
    /// Unix seconds (file modification time).
    pub time: i64,
    pub video: bool,
    pub favorite: bool,
    /// `file://` URL of the thumbnail, empty until it's made.
    pub thumb: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Album {
    pub name: String,
    pub count: usize,
    pub cover: String,
}

pub fn demo() -> bool {
    std::env::var("MOSAIC_PHOTOS_DEMO").as_deref() == Ok("1")
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

fn cache_dir() -> PathBuf {
    std::env::var("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|_| home().join(".cache")).join("mosaic-photos")
}

fn config_dir() -> PathBuf {
    std::env::var("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|_| home().join(".config")).join("mosaic")
}

/// ~/Pictures (from user-dirs if set), or the generated demo folder.
pub fn root() -> PathBuf {
    if demo() {
        return cache_dir().join("demo");
    }
    let dirs = fs::read_to_string(config_dir().parent().unwrap_or(Path::new(".")).join("user-dirs.dirs")).unwrap_or_default();
    for line in dirs.lines() {
        if let Some(v) = line.strip_prefix("XDG_PICTURES_DIR=") {
            let v = v.trim_matches('"').replace("$HOME", &home().to_string_lossy());
            return PathBuf::from(v);
        }
    }
    home().join("Pictures")
}

fn album_name(dir: &Path, root: &Path) -> String {
    if dir == root {
        return "Imagens".into();
    }
    let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    match name.as_str() {
        "Camera" | "Câmera" => "Rolo da câmera".into(),
        "Screenshots" => "Capturas de tela".into(),
        _ => name,
    }
}

fn favorites_file() -> PathBuf {
    config_dir().join("photos-favorites.json")
}

pub fn load_favorites() -> HashSet<String> {
    fs::read_to_string(favorites_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save_favorites(f: &HashSet<String>) {
    if demo() {
        return;
    }
    let _ = fs::create_dir_all(config_dir());
    let mut v: Vec<&String> = f.iter().collect();
    v.sort();
    let _ = fs::write(favorites_file(), serde_json::to_string_pretty(&v).unwrap_or_default());
}

/// Every image and video under the root (two folder levels deep), newest first.
pub fn scan(favorites: &HashSet<String>) -> Vec<Media> {
    let root = root();
    let mut out = Vec::new();
    let mut dirs = vec![(root.clone(), 0)];
    while let Some((dir, depth)) = dirs.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            if p.is_dir() {
                if depth < 2 {
                    dirs.push((p, depth + 1));
                }
                continue;
            }
            let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            let video = VIDEO_EXT.contains(&ext.as_str());
            if !video && !IMAGE_EXT.contains(&ext.as_str()) {
                continue;
            }
            let time = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            let path = p.to_string_lossy().into_owned();
            let thumb = thumb_path(&path, time);
            out.push(Media {
                favorite: favorites.contains(&path),
                album: album_name(&dir, &root),
                thumb: if thumb.exists() { format!("file://{}", thumb.display()) } else { String::new() },
                path,
                name,
                time,
                video,
            });
        }
    }
    out.sort_by(|a, b| b.time.cmp(&a.time).then(a.name.cmp(&b.name)));
    out
}

pub fn albums(media: &[Media]) -> Vec<Album> {
    let mut list: Vec<Album> = Vec::new();
    for m in media {
        match list.iter_mut().find(|a| a.name == m.album) {
            Some(a) => a.count += 1,
            None => list.push(Album { name: m.album.clone(), count: 1, cover: m.thumb.clone() }),
        }
    }
    // Camera roll first, then screenshots, then the rest by name.
    let rank = |n: &str| match n {
        "Rolo da câmera" => 0,
        "Capturas de tela" => 1,
        _ => 2,
    };
    list.sort_by(|a, b| rank(&a.name).cmp(&rank(&b.name)).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    list
}

fn thumb_path(path: &str, time: i64) -> PathBuf {
    let mut h = DefaultHasher::new();
    path.hash(&mut h);
    time.hash(&mut h);
    cache_dir().join(format!("{:016x}.png", h.finish()))
}

/// Make the thumbnail of one item if missing. Returns its URL.
pub fn make_thumb(m: &Media) -> Option<String> {
    let out = thumb_path(&m.path, m.time);
    if !out.exists() {
        fs::create_dir_all(cache_dir()).ok()?;
        if m.video {
            // A frame a second in, if ffmpeg is there.
            let ok = std::process::Command::new("ffmpeg")
                .args(["-loglevel", "error", "-y", "-ss", "1", "-i", &m.path, "-frames:v", "1", "-vf", "scale=320:-1"])
                .arg(&out)
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !ok {
                return None;
            }
        } else {
            let img = image::open(&m.path).ok()?;
            img.thumbnail(320, 320).save(&out).ok()?;
        }
    }
    Some(format!("file://{}", out.display()))
}

/// Delete = move to the freedesktop trash (~/.local/share/Trash), so a
/// mistake can be undone from a file manager.
pub fn trash(path: &str) -> std::io::Result<()> {
    let src = Path::new(path);
    let trash = std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join(".local/share"))
        .join("Trash");
    fs::create_dir_all(trash.join("files"))?;
    fs::create_dir_all(trash.join("info"))?;
    let base = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "foto".into());
    let mut name = base.clone();
    let mut i = 1;
    while trash.join("files").join(&name).exists() {
        name = format!("{i}.{base}");
        i += 1;
    }
    let now = std::process::Command::new("date").arg("+%Y-%m-%dT%H:%M:%S").output().ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    fs::write(
        trash.join("info").join(format!("{name}.trashinfo")),
        format!("[Trash Info]\nPath={}\nDeletionDate={now}\n", src.display()),
    )?;
    if fs::rename(src, trash.join("files").join(&name)).is_err() {
        // Different filesystem: copy, then remove.
        fs::copy(src, trash.join("files").join(&name))?;
        fs::remove_file(src)?;
    }
    Ok(())
}

/// Rotate an image a quarter turn clockwise, in place.
pub fn rotate(path: &str) -> Result<(), String> {
    let img = image::open(path).map_err(|e| e.to_string())?;
    img.rotate90().save(path).map_err(|e| e.to_string())
}

/// Open a video in Mosaic's Video app (or whatever the system has).
pub fn open_video(path: &str) {
    let launched = std::process::Command::new("mosaic-video").arg(path).spawn().is_ok();
    if !launched {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}

/// Demo pictures: coloured gradients spread over albums and dates.
pub fn make_demo() {
    let root = root();
    if root.join(".made").exists() {
        return;
    }
    let now = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let sets: [(&str, usize, i64); 5] = [
        ("Camera", 7, 0),
        ("Camera", 5, 86400),
        ("Camera", 6, 86400 * 40),
        ("Screenshots", 3, 3600 * 5),
        ("Viagem", 6, 86400 * 70),
    ];
    let palette = [(0, 80, 239), (229, 20, 0), (96, 169, 23), (250, 104, 0), (170, 0, 255), (0, 171, 169), (240, 163, 10), (216, 0, 115)];
    let mut n = 0;
    for (album, count, ago) in sets {
        let dir = root.join(album);
        let _ = fs::create_dir_all(&dir);
        for i in 0..count {
            let (r, g, b) = palette[(n + i) % palette.len()];
            let img = image::RgbImage::from_fn(480, 360, |x, y| {
                let t = (x + y) as f32 / 840.0;
                image::Rgb([(r as f32 * (1.0 - t * 0.6)) as u8, (g as f32 * (0.6 + t * 0.4)) as u8, (b as f32 * (1.0 - t * 0.3)) as u8])
            });
            let path = dir.join(format!("IMG_{:04}.png", n + i));
            let _ = img.save(&path);
            let when = now - ago - (i as i64) * 600;
            let _ = std::process::Command::new("touch").arg("-d").arg(format!("@{when}")).arg(&path).status();
        }
        n += count;
    }
    let _ = fs::write(root.join(".made"), "");
}
