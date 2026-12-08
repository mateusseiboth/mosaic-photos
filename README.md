# mosaic-photos

The Photos app of **Mosaic**, a Linux phone shell with the look of Windows Phone 8.1 / 10 Mobile.

| Collection | Albums | Album | Viewer |
|---|---|---|---|
| ![](docs/screenshots/collection.png) | ![](docs/screenshots/albums.png) | ![](docs/screenshots/album.png) | ![](docs/screenshots/viewer.png) |

(Screenshots use generated demo pictures, `MOSAIC_PHOTOS_DEMO=1`.)

## What it does

- **coleção**: every picture and video under `~/Pictures` (two folder levels deep, `XDG_PICTURES_DIR` respected), newest first, grouped under "hoje", "ontem" and month headers, four to a row.
- **álbuns**: one album per folder — "Rolo da câmera" (`Camera`), "Capturas de tela" (`Screenshots`), then the others — with a cover and a count.
- **favoritos**: the pictures starred in the viewer (`~/.config/mosaic/photos-favorites.json`).
- Viewer: swipe between pictures, pinch or double-tap to zoom, tap to show/hide the AppBar: favorito, excluir (moves the file to the freedesktop trash, `~/.local/share/Trash`, after a confirmation), girar (rotates the image file a quarter turn). Compartilhar is there but disabled for now.
- Videos in the collection open in [mosaic-video](https://github.com/mateusseiboth/mosaic-video).
- "compartilhar" in the viewer lists the installed ways to share: Email (opens a new message with the picture attached, `mosaic-mail mailto:?attach=…`) and Bluetooth (`bluetooth-sendto`). The viewer's app bar is dark over the picture in both themes.
- Thumbnails are made in Rust (`image` crate; a video frame with `ffmpeg` when installed) on a worker thread and cached in `~/.cache/mosaic-photos`.

Part of Mosaic — see [mosaic-shell](https://github.com/mateusseiboth/mosaic-shell) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls).

## Building

Needs Rust, Qt 6 (Base, Declarative) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) next to this repository:

```sh
git clone https://github.com/mateusseiboth/mosaic-controls
git clone https://github.com/mateusseiboth/mosaic-photos
cd mosaic-photos
cargo run                        # your ~/Pictures
MOSAIC_PHOTOS_DEMO=1 cargo run   # generated pictures, changes nothing
```

Install `target/release/mosaic-photos` in `PATH` and `dist/org.mosaic.Photos.desktop` in `/usr/share/applications`. `ffmpeg` is optional (video thumbnails).

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
