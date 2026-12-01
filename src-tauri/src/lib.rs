use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Url, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

const START_URL: &str = "https://play.d2lang.com/";

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

/// 初期ページ（クエリ・フラグメントは無視）への遷移かどうか。リロード等を許可するために使う。
fn is_start_page(url: &Url, start: &Url) -> bool {
    url.scheme() == start.scheme()
        && url.host_str() == start.host_str()
        && url.port_or_known_default() == start.port_or_known_default()
        && url.path() == start.path()
}

/// 既定のブラウザで URL を開く。http(s) / mailto 以外は開かない。
fn open_in_browser(app: &AppHandle, url: &Url) {
    if !matches!(url.scheme(), "http" | "https" | "mailto") {
        return;
    }
    if let Err(e) = app.opener().open_url(url.as_str(), None::<&str>) {
        eprintln!("failed to open {url} in browser: {e}");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .setup(|app| {
            let start: Url = START_URL.parse().expect("invalid START_URL");

            let nav_app = app.handle().clone();
            let nav_start = start.clone();
            let new_win_app = app.handle().clone();

            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(start))
                .title("d2-playground")
                .inner_size(800.0, 600.0)
                // 画面遷移: 初期ページ以外はブロックして既定のブラウザで開く
                .on_navigation(move |url| {
                    if is_start_page(url, &nav_start) {
                        true
                    } else {
                        open_in_browser(&nav_app, url);
                        false
                    }
                })
                // window.open / target="_blank": アプリ内ウィンドウは作らずブラウザで開く
                .on_new_window(move |url, _features| {
                    open_in_browser(&new_win_app, &url);
                    NewWindowResponse::Deny
                })
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
