//! `Gallery` QML element: the library as JSON, thumbnails made on a worker
//! thread, and the actions of the viewer's AppBar.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("app_id.h");
        fn set_desktop_file_name(name: &QString);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// All items, newest first.
        #[qproperty(QString, items_json)]
        #[qproperty(QString, albums_json)]
        type Gallery = super::GalleryRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut Gallery>);
        #[qinvokable]
        fn toggle_favorite(self: Pin<&mut Gallery>, path: &QString);
        /// Move to the trash.
        #[qinvokable]
        fn remove(self: Pin<&mut Gallery>, path: &QString);
        #[qinvokable]
        fn rotate(self: Pin<&mut Gallery>, path: &QString);
        #[qinvokable]
        fn open_video(self: &Gallery, path: &QString);
        /// JSON: [{id, name}], the installed ways to share.
        #[qinvokable]
        fn share_targets(self: &Gallery) -> QString;
        #[qinvokable]
        fn share(self: &Gallery, target: &QString, path: &QString) -> bool;

        #[qsignal]
        fn failed(self: Pin<&mut Gallery>, message: &QString);
    }

    impl cxx_qt::Threading for Gallery {}
    impl cxx_qt::Initialize for Gallery {}
}

use core::pin::Pin;
use std::collections::HashSet;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

use crate::library::{self, Media};

#[derive(Default)]
pub struct GalleryRust {
    items_json: QString,
    albums_json: QString,
    items: Vec<Media>,
    favorites: HashSet<String>,
    /// Bumped on every refresh so stale thumbnail workers stop.
    generation: u64,
}

impl cxx_qt::Initialize for qobject::Gallery {
    fn initialize(mut self: Pin<&mut Self>) {
        if library::demo() {
            library::make_demo();
        }
        self.as_mut().rust_mut().favorites = library::load_favorites();
        self.refresh();
    }
}

impl qobject::Gallery {
    fn publish(mut self: Pin<&mut Self>) {
        let items = serde_json::to_string(&self.items).unwrap_or_else(|_| "[]".into());
        let albums = serde_json::to_string(&library::albums(&self.items)).unwrap_or_else(|_| "[]".into());
        self.as_mut().set_items_json(QString::from(&items));
        self.as_mut().set_albums_json(QString::from(&albums));
    }

    fn refresh(mut self: Pin<&mut Self>) {
        let items = library::scan(&self.favorites);
        let missing: Vec<Media> = items.iter().filter(|m| m.thumb.is_empty()).cloned().collect();
        let generation = {
            let mut r = self.as_mut().rust_mut();
            r.items = items;
            r.generation += 1;
            r.generation
        };
        self.as_mut().publish();
        if missing.is_empty() {
            return;
        }
        // Thumbnails in the background, handed back in small batches.
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let mut batch: Vec<(String, String)> = Vec::new();
            let mut last = std::time::Instant::now();
            for m in missing {
                if let Some(url) = library::make_thumb(&m) {
                    batch.push((m.path.clone(), url));
                }
                if batch.len() >= 12 || last.elapsed().as_millis() > 400 {
                    let b = std::mem::take(&mut batch);
                    if qt.queue(move |o| o.add_thumbs(generation, b)).is_err() {
                        return;
                    }
                    last = std::time::Instant::now();
                }
            }
            if !batch.is_empty() {
                let _ = qt.queue(move |o| o.add_thumbs(generation, batch));
            }
        });
    }

    fn add_thumbs(mut self: Pin<&mut Self>, generation: u64, thumbs: Vec<(String, String)>) {
        if generation != self.generation {
            return;
        }
        {
            let mut r = self.as_mut().rust_mut();
            for (path, url) in thumbs {
                if let Some(m) = r.items.iter_mut().find(|m| m.path == path) {
                    m.thumb = url;
                }
            }
        }
        self.publish();
    }

    fn toggle_favorite(mut self: Pin<&mut Self>, path: &QString) {
        let p = path.to_string();
        {
            let mut r = self.as_mut().rust_mut();
            let fav = if r.favorites.remove(&p) {
                false
            } else {
                r.favorites.insert(p.clone());
                true
            };
            if let Some(m) = r.items.iter_mut().find(|m| m.path == p) {
                m.favorite = fav;
            }
            library::save_favorites(&r.favorites);
        }
        self.publish();
    }

    fn remove(mut self: Pin<&mut Self>, path: &QString) {
        let p = path.to_string();
        if !library::demo()
            && let Err(e) = library::trash(&p)
        {
            self.as_mut().failed(&QString::from(&format!("Não foi possível excluir: {e}")));
            return;
        }
        self.as_mut().rust_mut().items.retain(|m| m.path != p);
        self.publish();
    }

    fn rotate(mut self: Pin<&mut Self>, path: &QString) {
        let p = path.to_string();
        if library::demo() {
            return;
        }
        if let Err(e) = library::rotate(&p) {
            self.as_mut().failed(&QString::from(&format!("Não foi possível girar: {e}")));
            return;
        }
        self.refresh();
    }

    fn open_video(&self, path: &QString) {
        library::open_video(&path.to_string());
    }
    fn share_targets(&self) -> QString {
        QString::from(&serde_json::to_string(&crate::share::installed_targets()).unwrap_or_else(|_| "[]".into()))
    }
    fn share(&self, target: &QString, path: &QString) -> bool {
        crate::share::share(&target.to_string(), &path.to_string())
    }
}
