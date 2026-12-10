//! NEKOSTAGE for macOS: starts the engine and shows web/ in a native window instead of a browser.
//! Projects, media and custom pictures go to ~/Library/Application Support/<identifier>,
//! videos to ~/Movies/NEKOSTAGE. ffmpeg comes from Homebrew (brew install ffmpeg).

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let paths = app.path();
            let data = paths.app_data_dir()?;
            // inside the .app bundle; when run with `cargo run` fall back to the source tree
            let web = paths.resource_dir()?.join("web");
            let web = if web.join("index.html").exists() { web } else { nekostage::find_dirs().web };
            let mut dirs = nekostage::Dirs::new(data.clone(), web);
            dirs.custom = data.join("custom");
            dirs.exports = paths.video_dir()?.join("NEKOSTAGE");
            let url = nekostage::start(dirs);
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url.parse()?))
                .title("NEKOSTAGE")
                .inner_size(1440.0, 900.0)
                .min_inner_size(1024.0, 640.0)
                // let the page get file drops (songs, stems, .mid) instead of Tauri
                .disable_drag_drop_handler()
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("NEKOSTAGE failed to start");
}
