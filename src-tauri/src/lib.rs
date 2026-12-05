mod bgremove;
mod deps;
mod download;
mod fsutil;
mod images;
mod jobs;
mod media;
mod net;
mod proc;
mod utils;

use tauri::Manager;

pub type CmdResult<T> = Result<T, String>;

/// Hataları ön yüze okunabilir metin olarak taşır (anyhow bağlamı dahil).
pub trait OrStr<T> {
    fn s(self) -> Result<T, String>;
}

impl<T, E: Into<anyhow::Error>> OrStr<T> for Result<T, E> {
    fn s(self) -> Result<T, String> {
        self.map_err(|e| format!("{:#}", e.into()))
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            app.manage(jobs::Jobs::new(app.handle().clone()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            fsutil::collect_files,
            fsutil::default_output_dir,
            fsutil::reveal_path,
            fsutil::open_path,
            jobs::cancel_job,
            deps::deps_status,
            deps::install_dep,
            media::media_probe,
            media::media_convert,
            media::media_trim,
            media::media_compress,
            media::media_gif,
            media::media_frame,
            download::url_info,
            download::download_media,
            download::download_gallery,
            download::thumb_lookup,
            download::save_image_url,
            images::image_convert,
            images::image_preview,
            images::color_key,
            bgremove::models_status,
            bgremove::install_model,
            bgremove::bg_remove,
            utils::hash_files,
            utils::qr_matrix,
            utils::qr_save,
        ])
        .run(tauri::generate_context!())
        .expect("uygulama başlatılamadı");
}
