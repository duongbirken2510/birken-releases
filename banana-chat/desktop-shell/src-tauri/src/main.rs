#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod fmess_bridge;

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Mutex, OnceLock,
};
use std::time::Duration;
use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    webview::WebviewWindowBuilder,
    AppHandle, Listener, Manager, PhysicalPosition, Position, UserAttentionType, WebviewUrl,
    WindowEvent, Wry,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const TRAY_ID: &str = "banana-chat-tray";
const BANANA_OS_URL: &str = "https://banana.deta.vn";
const BANANA_TRAY_BASE_RGBA: &[u8; 4096] = include_bytes!("../icons/banana-32.rgba");

/// Deduplication state for System Tray icon & tooltip (Round 1 Audit Rule)
static LAST_TRAY_UNREAD: OnceLock<Mutex<u32>> = OnceLock::new();
/// Toggle for notification chime sound (persisted in desktop-prefs.json)
static SOUND_ENABLED: AtomicBool = AtomicBool::new(true);
/// Toggle for corner popup window (persisted in desktop-prefs.json)
static POPUP_ENABLED: AtomicBool = AtomicBool::new(true);
/// User-configured Banana Chat server origin (e.g. "https://chat.deta.vn" or "http://localhost:7776")
static CONFIGURED_SERVER_URL: OnceLock<Mutex<Option<String>>> = OnceLock::new();
/// Extracted hostname of CONFIGURED_SERVER_URL so custom self-hosted domains open natively inside the window
static CONFIGURED_SERVER_HOST: OnceLock<Mutex<Option<String>>> = OnceLock::new();
/// Initial bundled launcher URL (`.../index.html?pick=1`) captured at startup for "Switch Server"
static LAUNCHER_PICKER_URL: OnceLock<tauri::Url> = OnceLock::new();
/// Monotonic counter so auto-hide timers only hide the current toast
static TOAST_GENERATION: AtomicU64 = AtomicU64::new(0);
/// Pre-synthesized 16-bit PCM WAV buffer in RAM for instant 0ms Win32 PlaySoundW
static CHIME_WAV_BUFFER: OnceLock<Vec<u8>> = OnceLock::new();

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DesktopPrefs {
    #[serde(default = "default_true")]
    sound_enabled: bool,
    #[serde(default = "default_true")]
    popup_enabled: bool,
    #[serde(default)]
    server_url: Option<String>,
}

impl Default for DesktopPrefs {
    fn default() -> Self {
        Self {
            sound_enabled: true,
            popup_enabled: true,
            server_url: None,
        }
    }
}

struct TrayMenuHandles {
    sound_item: MenuItem<Wry>,
    popup_item: MenuItem<Wry>,
    server_item: MenuItem<Wry>,
}

fn normalize_server_origin_and_host(raw: &str) -> Result<(String, String), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Empty server URL".to_string());
    }
    let forbidden = ['"', '\'', '`', '$', '|', ';', '\n', '\r', '<', '>'];
    if trimmed.chars().any(|c| forbidden.contains(&c)) {
        return Err("Invalid characters in server URL".to_string());
    }
    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else if trimmed.starts_with("localhost")
        || trimmed.starts_with("127.0.0.1")
        || trimmed.starts_with("192.168.")
        || trimmed.starts_with("10.")
    {
        format!("http://{}", trimmed)
    } else {
        format!("https://{}", trimmed)
    };
    let parsed = tauri::Url::parse(&with_scheme).map_err(|e| e.to_string())?;
    let scheme = parsed.scheme();
    if scheme != "http" && scheme != "https" {
        return Err("Unsupported URL scheme".to_string());
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| "Missing host in URL".to_string())?
        .to_lowercase();
    let origin = match parsed.port() {
        Some(port) => format!("{}://{}:{}", scheme, host, port),
        None => format!("{}://{}", scheme, host),
    };
    Ok((origin, host))
}

fn get_configured_server_url() -> Option<String> {
    let lock = CONFIGURED_SERVER_URL.get_or_init(|| Mutex::new(None));
    lock.lock().unwrap_or_else(|p| p.into_inner()).clone()
}

fn get_configured_server_host() -> Option<String> {
    let lock = CONFIGURED_SERVER_HOST.get_or_init(|| Mutex::new(None));
    lock.lock().unwrap_or_else(|p| p.into_inner()).clone()
}

fn store_configured_server(url_opt: Option<&str>) {
    let mut clean_url: Option<String> = None;
    let mut clean_host: Option<String> = None;
    if let Some(raw) = url_opt {
        if let Ok((origin, host)) = normalize_server_origin_and_host(raw) {
            clean_url = Some(origin);
            clean_host = Some(host);
        }
    }
    *CONFIGURED_SERVER_URL
        .get_or_init(|| Mutex::new(None))
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = clean_url;
    *CONFIGURED_SERVER_HOST
        .get_or_init(|| Mutex::new(None))
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = clean_host;
}

fn prefs_file_path() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return Some(
                PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("vn.banana.chat.crm")
                    .join("desktop-prefs.json"),
            );
        }
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return Some(
            PathBuf::from(appdata)
                .join("vn.banana.chat.crm")
                .join("desktop-prefs.json"),
        );
    }
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        return Some(
            PathBuf::from(home)
                .join(".banana-chat-desktop")
                .join("desktop-prefs.json"),
        );
    }
    None
}

fn load_saved_prefs() -> DesktopPrefs {
    let Some(path) = prefs_file_path() else {
        return DesktopPrefs::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return DesktopPrefs::default();
    };
    let clean = raw.trim_start_matches('\u{feff}');
    serde_json::from_str::<DesktopPrefs>(clean).unwrap_or_default()
}

fn save_prefs_to_disk(prefs: &DesktopPrefs) {
    let Some(path) = prefs_file_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(prefs) {
        let _ = fs::write(path, json);
    }
}

fn current_prefs() -> DesktopPrefs {
    DesktopPrefs {
        sound_enabled: SOUND_ENABLED.load(Ordering::Relaxed),
        popup_enabled: POPUP_ENABLED.load(Ordering::Relaxed),
        server_url: get_configured_server_url(),
    }
}

fn sound_menu_label(enabled: bool) -> &'static str {
    if enabled {
        "🔔 Chuông báo tin nhắn: Đang BẬT"
    } else {
        "🔕 Chuông báo tin nhắn: Đang TẮT"
    }
}

fn popup_menu_label(enabled: bool) -> &'static str {
    if enabled {
        "💬 Popup góc màn hình: Đang BẬT"
    } else {
        "🚫 Popup góc màn hình: Đang TẮT"
    }
}

fn server_menu_label(server_url: Option<&str>) -> String {
    if let Some(raw) = server_url {
        if let Ok((_origin, host)) = normalize_server_origin_and_host(raw) {
            return format!("🌐 Đổi máy chủ kết nối ({})...", host);
        }
    }
    "🌐 Đổi máy chủ kết nối...".to_string()
}

fn update_tray_menu_labels(app: &AppHandle, prefs: &DesktopPrefs) {
    if let Some(handles) = app.try_state::<TrayMenuHandles>() {
        let _ = handles.sound_item.set_text(sound_menu_label(prefs.sound_enabled));
        let _ = handles.popup_item.set_text(popup_menu_label(prefs.popup_enabled));
        let _ = handles
            .server_item
            .set_text(server_menu_label(prefs.server_url.as_deref()));
    }
}

fn push_prefs_to_webview(app: &AppHandle, prefs: &DesktopPrefs) {
    if let Some(main_win) = app.get_webview_window("main") {
        if let Ok(json) = serde_json::to_string(prefs) {
            let js = format!(
                "if(window.__onRustDesktopPrefsChanged)window.__onRustDesktopPrefsChanged({});",
                json
            );
            let _ = main_win.eval(&js);
        }
    }
}

#[cfg(target_os = "windows")]
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(psz_sound: *const u8, hmod: usize, fdw_sound: u32) -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "user32")]
extern "system" {
    fn ShowWindow(hwnd: isize, n_cmd_show: i32) -> i32;
    fn SetWindowPos(
        hwnd: isize,
        hwnd_insert_after: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        u_flags: u32,
    ) -> i32;
    fn GetWindowLongPtrW(hwnd: isize, n_index: i32) -> isize;
    fn SetWindowLongPtrW(hwnd: isize, n_index: i32, dw_new_long: isize) -> isize;
}

#[cfg(target_os = "windows")]
fn show_toast_window_no_activate(toast_win: &tauri::WebviewWindow) {
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOPMOST: isize = 0x00000008;
    const WS_EX_TOOLWINDOW: isize = 0x00000080;
    const WS_EX_NOACTIVATE: isize = 0x08000000;
    const SW_SHOWNOACTIVATE: i32 = 4;
    const HWND_TOPMOST: isize = -1;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_SHOWWINDOW: u32 = 0x0040;

    if let Ok(hwnd) = toast_win.hwnd() {
        let raw_hwnd = hwnd.0 as isize;
        unsafe {
            let cur_ex = GetWindowLongPtrW(raw_hwnd, GWL_EXSTYLE);
            let desired_ex = cur_ex | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
            if cur_ex != desired_ex {
                SetWindowLongPtrW(raw_hwnd, GWL_EXSTYLE, desired_ex);
            }
        }
        // Notify Tauri/WebView2 controller (`put_IsVisible(TRUE)`) so CSS/JS timers run unthrottled;
        // WS_EX_NOACTIVATE + focusable:false prevents stealing keyboard focus.
        let _ = toast_win.show();
        unsafe {
            ShowWindow(raw_hwnd, SW_SHOWNOACTIVATE);
            SetWindowPos(
                raw_hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        return;
    }
    let _ = toast_win.show();
    let _ = toast_win.set_always_on_top(true);
}

fn hide_toast_window_reliable(app: &AppHandle) {
    let app_for_ui = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(w) = app_for_ui.get_webview_window("toast") {
            let _ = w.hide();
            #[cfg(target_os = "windows")]
            if let Ok(hwnd) = w.hwnd() {
                unsafe {
                    ShowWindow(hwnd.0 as isize, 0 /* SW_HIDE */);
                }
            }
        }
    });
}

/// Synthesize a crisp, pleasant 2-tone Marimba/Bell Chime ("Ting-ting!")
/// as an in-memory 44.1 kHz 16-bit Mono PCM WAV buffer (~33 KB in RAM, 0 disk I/O).
fn build_zalo_chime_wav() -> Vec<u8> {
    let sample_rate: u32 = 44_100;
    let duration_ms: u32 = 420;
    let num_samples: usize = ((sample_rate * duration_ms) / 1000) as usize;
    let data_len: u32 = (num_samples * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_len as usize);

    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());

    let split_sample = ((sample_rate * 105) / 1000) as usize;
    let tau = std::f32::consts::TAU;

    for i in 0..num_samples {
        let (freq, local_t, attack_s, decay_rate) = if i < split_sample {
            let t = i as f32 / sample_rate as f32;
            (880.0_f32, t, 0.004_f32, 14.0_f32)
        } else {
            let t = (i - split_sample) as f32 / sample_rate as f32;
            (1318.51_f32, t, 0.004_f32, 10.5_f32)
        };

        let attack = (local_t / attack_s).clamp(0.0, 1.0);
        let decay = (-local_t * decay_rate).exp();
        let env = attack * decay;

        let fundamental = (tau * freq * local_t).sin();
        let harmonic2 = 0.30 * (tau * (freq * 2.0) * local_t).sin() * (-local_t * 20.0).exp();
        let harmonic3 = 0.12 * (tau * (freq * 3.0) * local_t).sin() * (-local_t * 32.0).exp();

        let sample_f = ((fundamental + harmonic2 + harmonic3) * env * 0.62).clamp(-1.0, 1.0);
        let sample_i16 = (sample_f * 32760.0) as i16;
        wav.extend_from_slice(&sample_i16.to_le_bytes());
    }

    wav
}

/// Play the synthesized WAV chime natively on Windows (`PlaySoundW`) and macOS (`afplay`),
/// working even when the main window is hidden in the System Tray / Menu Bar.
fn play_zalo_chime_native() {
    #[cfg(target_os = "windows")]
    {
        let wav = CHIME_WAV_BUFFER.get_or_init(build_zalo_chime_wav);
        const SND_ASYNC: u32 = 0x0001;
        const SND_NODEFAULT: u32 = 0x0002;
        const SND_MEMORY: u32 = 0x0004;
        unsafe {
            PlaySoundW(wav.as_ptr(), 0, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
        }
    }

    #[cfg(target_os = "macos")]
    {
        let wav = CHIME_WAV_BUFFER.get_or_init(build_zalo_chime_wav);
        let chime_path = std::env::temp_dir().join("banana-chat-chime-v1.wav");
        if !chime_path.exists() {
            let _ = fs::write(&chime_path, wav);
        }
        let _ = Command::new("/usr/bin/afplay").arg(&chime_path).spawn();
    }
}

/// Position and show the corner Toast Popup without stealing focus,
/// and schedule an automatic 5-second dismissal.
fn show_zalo_toast_popup(
    app: &AppHandle,
    sender: &str,
    preview: &str,
    conv_id: &str,
    avatar_url: &str,
) {
    let Some(toast_win) = app.get_webview_window("toast") else {
        return;
    };

    if let Ok(Some(monitor)) = toast_win.primary_monitor() {
        let mon_size = monitor.size();
        let mon_pos = monitor.position();
        let scale = monitor.scale_factor();
        let win_w = (356.0 * scale) as i32;
        let win_h = (98.0 * scale) as i32;
        let margin_right = (18.0 * scale) as i32;

        let x = mon_pos.x + (mon_size.width as i32) - win_w - margin_right;
        #[cfg(target_os = "macos")]
        let y = mon_pos.y + (38.0 * scale) as i32;
        #[cfg(not(target_os = "macos"))]
        let y = {
            let margin_bottom = (58.0 * scale) as i32;
            mon_pos.y + (mon_size.height as i32) - win_h - margin_bottom
        };
        let _ = toast_win.set_position(Position::Physical(PhysicalPosition::new(x, y)));
    }

    let sender_json =
        serde_json::to_string(sender).unwrap_or_else(|_| "\"Khách hàng\"".to_string());
    let preview_json =
        serde_json::to_string(preview).unwrap_or_else(|_| "\"Tin nhắn mới\"".to_string());
    let conv_json = serde_json::to_string(conv_id).unwrap_or_else(|_| "\"\"".to_string());
    let avatar_json = serde_json::to_string(avatar_url).unwrap_or_else(|_| "\"\"".to_string());

    let js = format!(
        "if(window.__updateToastPayload)window.__updateToastPayload({},{},{},{});",
        sender_json, preview_json, conv_json, avatar_json
    );

    let app_for_show = app.clone();
    let js_initial = js.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(tw) = app_for_show.get_webview_window("toast") {
            #[cfg(target_os = "windows")]
            show_toast_window_no_activate(&tw);
            #[cfg(not(target_os = "windows"))]
            {
                let _ = tw.show();
                let _ = tw.set_always_on_top(true);
            }
            let _ = tw.eval(&js_initial);
        }
    });

    let gen = TOAST_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let app_clone = app.clone();
    let js_retry = js.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(80));
        if TOAST_GENERATION.load(Ordering::SeqCst) == gen {
            if let Some(w) = app_clone.get_webview_window("toast") {
                let _ = w.eval(&js_retry);
            }
        }
        std::thread::sleep(Duration::from_millis(5000));
        if TOAST_GENERATION.load(Ordering::SeqCst) == gen {
            hide_toast_window_reliable(&app_clone);
        }
    });
}

/// Render genuine 32x32 Banana Chat icon with optional red unread dot badge in top-right corner.
pub(crate) fn render_chat_tray_icon(unread_count: u32) -> Image<'static> {
    let size: usize = 32;
    let mut rgba = BANANA_TRAY_BASE_RGBA.to_vec();

    if unread_count > 0 {
        let badge_cx = 25.5_f32;
        let badge_cy = 6.5_f32;
        let badge_r = 5.6_f32;

        for y in 0..size {
            for x in 0..size {
                let fx = x as f32 + 0.5;
                let fy = y as f32 + 0.5;
                let bdx = fx - badge_cx;
                let bdy = fy - badge_cy;
                let bdist = (bdx * bdx + bdy * bdy).sqrt();

                if bdist <= badge_r + 1.1 {
                    let idx = (y * size + x) * 4;
                    let (sr, sg, sb, sa): (f32, f32, f32, f32) = if bdist <= 1.7 {
                        (255.0, 255.0, 255.0, 1.0)
                    } else if bdist <= badge_r - 0.5 {
                        (239.0, 68.0, 68.0, 1.0)
                    } else {
                        let edge_alpha = (badge_r + 1.1 - bdist).clamp(0.0, 1.0);
                        (255.0, 255.0, 255.0, edge_alpha)
                    };

                    let da = rgba[idx + 3] as f32 / 255.0;
                    let out_a = sa + da * (1.0 - sa);
                    if out_a > 0.001 {
                        let dr = rgba[idx] as f32;
                        let dg = rgba[idx + 1] as f32;
                        let db = rgba[idx + 2] as f32;
                        rgba[idx] = ((sr * sa + dr * da * (1.0 - sa)) / out_a).clamp(0.0, 255.0) as u8;
                        rgba[idx + 1] = ((sg * sa + dg * da * (1.0 - sa)) / out_a).clamp(0.0, 255.0) as u8;
                        rgba[idx + 2] = ((sb * sa + db * da * (1.0 - sa)) / out_a).clamp(0.0, 255.0) as u8;
                        rgba[idx + 3] = (out_a * 255.0).clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
    }

    Image::new_owned(rgba, size as u32, size as u32)
}

/// Strictly validated external URL opener (Round 5 Security Audit Rule)
pub(crate) fn open_external_url_safe(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("Blocked non-HTTP(S) URL scheme".to_string());
    }
    let forbidden = ['"', '\'', '`', '$', '|', ';', '\n', '\r', '<', '>'];
    if trimmed.chars().any(|c| forbidden.contains(&c)) {
        return Err("Blocked URL containing shell metacharacters".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", trimmed])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

fn is_allowed_crm_host(host: &str) -> bool {
    let lower = host.to_lowercase();
    if lower == "localhost"
        || lower == "127.0.0.1"
        || lower == "tauri.localhost"
        || lower.ends_with(".deta.vn")
        || lower.ends_with(".stepwell.vn")
    {
        return true;
    }
    if let Some(configured_host) = get_configured_server_host() {
        if lower == configured_host {
            return true;
        }
    }
    // Allow private LAN self-hosted Banana Chat servers (e.g. 192.168.1.5:7776, 10.x.x.x, 172.16-31.x.x)
    if let Ok(ip) = lower.parse::<std::net::Ipv4Addr>() {
        return ip.is_private() || ip.is_loopback();
    }
    false
}

#[cfg(target_os = "macos")]
const HOTKEY_ZALO_LABEL: &str = "Option+Z";
#[cfg(not(target_os = "macos"))]
const HOTKEY_ZALO_LABEL: &str = "Alt+Z";

#[cfg(target_os = "macos")]
const HOTKEY_FMESS_LABEL: &str = "Option+M";
#[cfg(not(target_os = "macos"))]
const HOTKEY_FMESS_LABEL: &str = "Alt+M";

fn navigate_to_server_picker(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if let Some(picker_url) = LAUNCHER_PICKER_URL.get() {
            let _ = window.navigate(picker_url.clone());
        } else {
            #[cfg(target_os = "windows")]
            let fallback_str = "http://tauri.localhost/index.html?pick=1";
            #[cfg(not(target_os = "windows"))]
            let fallback_str = "tauri://localhost/index.html?pick=1";
            if let Ok(fallback) = tauri::Url::parse(fallback_str) {
                let _ = window.navigate(fallback);
            }
        }
    }
    handle_unread_update(app, 0);
    show_and_focus_main_window(app);
}

fn show_and_focus_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let is_visible = window.is_visible().unwrap_or(false);
        let is_focused = window.is_focused().unwrap_or(false);
        let is_minimized = window.is_minimized().unwrap_or(false);

        if is_visible && is_focused && !is_minimized {
            let _ = window.hide();
        } else {
            show_and_focus_main_window(app);
        }
    }
}

fn handle_unread_update(app: &AppHandle, count: u32) {
    let lock = LAST_TRAY_UNREAD.get_or_init(|| Mutex::new(u32::MAX));
    let mut prev = match lock.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    if *prev == count {
        return;
    }

    let increased = *prev != u32::MAX && count > *prev;
    *prev = count;
    drop(prev);

    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_icon(Some(render_chat_tray_icon(count)));
        let tooltip = if count > 0 {
            format!("Banana Chat — Có {} hội thoại chưa đọc ({})", count, HOTKEY_ZALO_LABEL)
        } else {
            format!("Banana Chat — Đang trực tuyến ({})", HOTKEY_ZALO_LABEL)
        };
        let _ = tray.set_tooltip(Some(tooltip));
    }

    if let Some(window) = app.get_webview_window("main") {
        let title = if count > 0 {
            format!("({}) Banana Chat Cockpit", count)
        } else {
            format!("Banana Chat Cockpit — Multi-Channel Chat CRM ({})", HOTKEY_ZALO_LABEL)
        };
        let _ = window.set_title(&title);
        #[cfg(not(target_os = "macos"))]
        let _ = window.set_icon(render_chat_tray_icon(count));

        if increased && !window.is_focused().unwrap_or(true) {
            let _ = window.request_user_attention(Some(UserAttentionType::Informational));
        }
    }
}

fn handle_incoming_notification(
    app: &AppHandle,
    sender: &str,
    preview: &str,
    conv_id: &str,
    avatar_url: &str,
    play_sound_override: Option<bool>,
    show_popup_override: Option<bool>,
) {
    let do_sound = play_sound_override.unwrap_or_else(|| SOUND_ENABLED.load(Ordering::Relaxed));
    let do_popup = show_popup_override.unwrap_or_else(|| POPUP_ENABLED.load(Ordering::Relaxed));

    if !do_sound && !do_popup {
        return;
    }

    if do_sound {
        play_zalo_chime_native();
    }
    if do_popup {
        show_zalo_toast_popup(app, sender, preview, conv_id, avatar_url);
    }

    if let Some(window) = app.get_webview_window("main") {
        if !window.is_focused().unwrap_or(true) {
            let _ = window.request_user_attention(Some(UserAttentionType::Informational));
        }
    }
}

#[tauri::command]
fn get_desktop_prefs() -> DesktopPrefs {
    current_prefs()
}

#[tauri::command]
fn set_desktop_prefs(app: AppHandle, sound_enabled: bool, popup_enabled: bool) -> DesktopPrefs {
    SOUND_ENABLED.store(sound_enabled, Ordering::Relaxed);
    POPUP_ENABLED.store(popup_enabled, Ordering::Relaxed);
    let prefs = DesktopPrefs {
        sound_enabled,
        popup_enabled,
        server_url: get_configured_server_url(),
    };
    save_prefs_to_disk(&prefs);
    update_tray_menu_labels(&app, &prefs);
    prefs
}

#[tauri::command]
fn set_server_url(app: AppHandle, server_url: String) -> Result<DesktopPrefs, String> {
    let (origin, _host) = normalize_server_origin_and_host(&server_url)?;
    store_configured_server(Some(&origin));
    let prefs = current_prefs();
    save_prefs_to_disk(&prefs);
    update_tray_menu_labels(&app, &prefs);
    Ok(prefs)
}

#[tauri::command]
fn connect_to_server(app: AppHandle, server_url: String) -> Result<DesktopPrefs, String> {
    let (origin, _host) = normalize_server_origin_and_host(&server_url)?;
    store_configured_server(Some(&origin));
    let prefs = current_prefs();
    save_prefs_to_disk(&prefs);
    update_tray_menu_labels(&app, &prefs);

    let target_str = format!("{}/chat", origin.trim_end_matches('/'));
    let target_url = tauri::Url::parse(&target_str).map_err(|e| e.to_string())?;
    if let Some(window) = app.get_webview_window("main") {
        window.navigate(target_url).map_err(|e| e.to_string())?;
    }
    show_and_focus_main_window(&app);
    Ok(prefs)
}

#[tauri::command]
fn open_server_picker(app: AppHandle) {
    navigate_to_server_picker(&app);
}

#[tauri::command]
fn sync_unread_badge(app: AppHandle, count: u32) {
    handle_unread_update(&app, count);
}

#[tauri::command]
fn notify_incoming_message(
    app: AppHandle,
    sender: String,
    preview: String,
    conv_id: Option<String>,
    avatar_url: Option<String>,
    play_sound: Option<bool>,
    show_popup: Option<bool>,
) {
    let cid = conv_id.unwrap_or_default();
    let av = avatar_url.unwrap_or_default();
    handle_incoming_notification(&app, &sender, &preview, &cid, &av, play_sound, show_popup);
}

#[tauri::command]
fn open_external_link(url: String) {
    let _ = open_external_url_safe(&url);
}

#[tauri::command]
fn dismiss_toast(app: AppHandle) {
    TOAST_GENERATION.fetch_add(1, Ordering::SeqCst);
    hide_toast_window_reliable(&app);
}

#[tauri::command]
fn activate_from_toast(app: AppHandle, conv_id: Option<String>) {
    dismiss_toast(app.clone());
    let cid = conv_id.unwrap_or_default();

    if let Some(thread_id) = cid.strip_prefix("fmess:") {
        fmess_bridge::focus_thread_in_personal_messenger(&app, thread_id);
        if let Some(main_win) = app.get_webview_window("main") {
            let _ = main_win.eval("if(window.__selectConvFromToast)window.__selectConvFromToast(\"fb:\");");
        }
        return;
    }

    show_and_focus_main_window(&app);

    if let Some(main_win) = app.get_webview_window("main") {
        let cid_json = serde_json::to_string(&cid).unwrap_or_else(|_| "\"\"".to_string());
        let js = format!(
            "if(window.__selectConvFromToast)window.__selectConvFromToast({});",
            cid_json
        );
        let _ = main_win.eval(&js);
    }
}

#[tauri::command]
fn open_personal_messenger(
    app: AppHandle,
    slot: Option<u32>,
    fb_user_id: Option<String>,
    force_new: Option<bool>,
) -> bool {
    fmess_bridge::open_or_focus_personal_messenger_slot(
        &app,
        slot.unwrap_or(1),
        fb_user_id.as_deref(),
        force_new.unwrap_or(false),
    );
    true
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopAppInfo {
    version: String,
    os: String,
    multi_profile_fb: bool,
}

#[tauri::command]
fn get_desktop_app_info() -> DesktopAppInfo {
    DesktopAppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        os: std::env::consts::OS.to_string(),
        multi_profile_fb: true,
    }
}

#[tauri::command]
async fn install_desktop_update(app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(target_os = "windows")]
        {
            let url = "https://github.com/duongbirken2510/birken-releases/releases/download/banana-chat-latest/Banana-Chat.exe";
            let out_path = std::env::temp_dir().join("Banana-Chat-Update-Setup.exe");
            let status = Command::new("curl.exe")
                .args([
                    "-fL",
                    "--retry",
                    "2",
                    "--max-time",
                    "120",
                    "-o",
                ])
                .arg(&out_path)
                .arg(url)
                .status()
                .map_err(|e| format!("Không gọi được trình tải cập nhật: {}", e))?;
            if !status.success() {
                return Err("Tải bộ cài Banana-Chat.exe mới thất bại (mạng gián đoạn)".to_string());
            }
            let meta = fs::metadata(&out_path).map_err(|e| e.to_string())?;
            if meta.len() < 500_000 {
                let _ = fs::remove_file(&out_path);
                return Err("File tải về không đầy đủ".to_string());
            }
            let head = fs::read(&out_path).map_err(|e| e.to_string())?;
            if head.len() < 2 || &head[0..2] != b"MZ" {
                let _ = fs::remove_file(&out_path);
                return Err("Chữ ký file bộ cài không hợp lệ".to_string());
            }
            Command::new(&out_path)
                .spawn()
                .map_err(|e| format!("Không khởi chạy được bộ cài: {}", e))?;
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(600));
                app.exit(0);
            });
            return Ok("started".to_string());
        }
        #[cfg(target_os = "macos")]
        {
            let url = "https://github.com/duongbirken2510/birken-releases/releases/download/banana-chat-latest/Banana-Chat.dmg";
            let home = std::env::var_os("HOME").ok_or_else(|| "Missing HOME".to_string())?;
            let out_path = PathBuf::from(home).join("Downloads").join("Banana-Chat.dmg");
            let status = Command::new("curl")
                .args(["-fL", "--retry", "2", "--max-time", "120", "-o"])
                .arg(&out_path)
                .arg(url)
                .status()
                .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err("Tải Banana-Chat.dmg thất bại".to_string());
            }
            let _ = Command::new("open").arg(&out_path).spawn();
            return Ok("downloaded_dmg".to_string());
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            let _ = app;
            Err("Hệ điều hành này không hỗ trợ tự cập nhật bộ cài".to_string())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn send_personal_messenger_reply(
    app: AppHandle,
    thread_id: String,
    text: String,
    fb_user_id: Option<String>,
) -> bool {
    fmess_bridge::dispatch_reply_to_personal_messenger(
        &app,
        &thread_id,
        &text,
        fb_user_id.as_deref(),
    )
}

#[tauri::command]
fn sync_personal_fb_account(
    window: tauri::WebviewWindow,
    app: AppHandle,
    fb_user_id: String,
    name: String,
    avatar_url: Option<String>,
) {
    fmess_bridge::register_fmess_window_owner(&fb_user_id, window.label());
    if let Some(main_win) = app.get_webview_window("main") {
        let payload = serde_json::json!({
            "fbUserId": fb_user_id,
            "name": name,
            "avatarUrl": avatar_url,
        });
        let js = format!(
            "if(window.__onBananaPersonalFbAccount)window.__onBananaPersonalFbAccount({});",
            payload
        );
        let _ = main_win.eval(&js);
    }
}

#[tauri::command]
fn sync_personal_fb_messages(
    window: tauri::WebviewWindow,
    app: AppHandle,
    payload_json: String,
) {
    let Ok(parsed) = serde_json::from_str::<fmess_bridge::PersonalFbIngestPayload>(&payload_json)
    else {
        return;
    };

    fmess_bridge::register_fmess_window_owner(&parsed.fb_user_id, window.label());

    let fmess_focused = window.is_focused().unwrap_or(false);
    let main_focused = app
        .get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false);

    if !fmess_focused {
        // Never pop the external corner toast window while the user is actively typing in `main`
        let allow_popup = !main_focused && POPUP_ENABLED.load(Ordering::Relaxed);
        for msg in &parsed.messages {
            if msg.is_self.unwrap_or(false) {
                continue;
            }
            let sender = msg
                .thread_name
                .as_deref()
                .or(msg.sender_name.as_deref())
                .unwrap_or("Messenger Cá nhân");
            let preview = msg.text.as_deref().unwrap_or("Bạn có tin nhắn mới");
            let avatar = msg
                .sender_avatar
                .as_deref()
                .or(msg.thread_avatar.as_deref())
                .unwrap_or("");
            let toast_conv_id = format!("fmess:{}", msg.thread_id);
            handle_incoming_notification(
                &app,
                sender,
                preview,
                &toast_conv_id,
                avatar,
                None,
                Some(allow_popup),
            );
        }
    }

    if let Some(main_win) = app.get_webview_window("main") {
        if let Ok(clean_json) = serde_json::to_string(&parsed) {
            let js = format!(
                "if(window.__onBananaPersonalFbMessages)window.__onBananaPersonalFbMessages({});",
                clean_json
            );
            let _ = main_win.eval(&js);
        }
    }
}

/// Document-Start Initialization Script (v4 — RBAC-safe, Vue-driven):
/// - Does NOT monkey-patch raw WebSockets or scrape out-of-scope banners; all incoming notifications
///   on v1.0.9+ are strictly gated by `useDesktopNotifications()` according to the staff member's
///   assigned Zalo/Fanpage accounts and saved Sound/Popup preferences.
/// - Syncs unread badge count to System Tray icon & tooltip.
/// - Opens external links (`target="_blank"` or external domains) safely in default OS browser.
/// - Provides fallback conversation jump if connected to a pre-v1.0.9 server.
const DESKTOP_BRIDGE_SCRIPT: &str = r#"
(function() {
  if (window.__BANANA_DESKTOP_V4__) return;
  window.__BANANA_DESKTOP_V4__ = true;

  let lastCount = -1;

  function invokeTauri(cmd, args, fallbackAction) {
    try {
      const internals = window.__TAURI_INTERNALS__;
      if (internals && typeof internals.invoke === "function") {
        internals.invoke(cmd, args).catch(function() {
          if (fallbackAction) {
            internals.invoke("plugin:event|emit", {
              event: "aio:bridge",
              payload: Object.assign({ action: fallbackAction }, args)
            }).catch(function() {});
          }
        });
        return true;
      }
    } catch (e) {}
    return false;
  }

  function detectUnreadCount() {
    try {
      const bodyText = document.body ? document.body.innerText : "";
      const summaryMatch = bodyText.match(/(\d+)\s+chưa đọc/i);
      if (summaryMatch) {
        const parsed = parseInt(summaryMatch[1], 10);
        if (!isNaN(parsed) && parsed >= 0) return parsed;
      }

      let total = 0;
      const badges = document.querySelectorAll('.ci-unread-count, .unread-badge, [data-unread-count]');
      badges.forEach(function(el) {
        const txt = (el.textContent || "").trim().replace('+', '');
        if (/^\d+$/.test(txt)) {
          total += parseInt(txt, 10) || 1;
        }
      });
      return total;
    } catch (e) {
      return 0;
    }
  }

  function pushUnreadState() {
    const count = detectUnreadCount();
    if (count === lastCount) return;
    lastCount = count;
    invokeTauri("sync_unread_badge", { count: count }, "unread");
  }

  // Fallback for pre-v1.0.9 servers that have not registered Vue's __selectConvFromToast yet
  if (!window.__selectConvFromToast) {
    window.__selectConvFromToast = function(convId) {
      try {
        if (convId) {
          window.location.assign("/chat/" + encodeURIComponent(convId));
          return;
        }
        const firstUnread = document.querySelector('.conv-item.unread') || document.querySelector('.conv-item');
        if (firstUnread && typeof firstUnread.click === 'function') {
          firstUnread.click();
        }
      } catch (e) {}
    };
  }

  // Fallback ONLY for pre-v1.0.9 servers (where __BANANA_VUE_NOTIFIER_ACTIVE__ is not set):
  // listens to Vue's RBAC-filtered 'chat:inbound-message' event (which already drops out-of-scope nicks).
  let lastLegacyNotifyAt = 0;
  window.addEventListener('chat:inbound-message', function() {
    if (window.__BANANA_VUE_NOTIFIER_ACTIVE__) return;
    const now = Date.now();
    if (now - lastLegacyNotifyAt < 700) return;
    lastLegacyNotifyAt = now;
    setTimeout(function() {
      if (window.__BANANA_VUE_NOTIFIER_ACTIVE__) return;
      let sender = "Khách hàng mới";
      let preview = "Bạn có tin nhắn mới";
      try {
        const topRow = document.querySelector('.conv-item.unread') || document.querySelector('.conv-item');
        if (topRow) {
          const n = topRow.querySelector('.ci-name');
          const p = topRow.querySelector('.ci-preview');
          if (n && n.textContent) sender = n.textContent.replace(/[👥🔒📌]/g, "").trim() || sender;
          if (p && p.textContent && !p.textContent.trim().startsWith("Bạn:") && !p.textContent.trim().startsWith("{")) preview = p.textContent.trim();
        }
      } catch (e) {}
      invokeTauri("notify_incoming_message", { sender: sender, preview: preview, convId: "" }, "notify");
      pushUnreadState();
    }, 200);
  });

  function isExternalHttpUrl(rawHref) {
    if (!rawHref) return null;
    try {
      const u = new URL(rawHref, window.location.origin);
      if (u.protocol !== "http:" && u.protocol !== "https:") return null;
      if (u.hostname === window.location.hostname || u.hostname === "tauri.localhost") {
        return null;
      }
      return u.href;
    } catch (e) {
      return null;
    }
  }

  document.addEventListener('click', function(e) {
    const anchor = e.target && e.target.closest ? e.target.closest('a[href]') : null;
    if (!anchor) return;
    const rawHref = anchor.getAttribute('href') || '';
    if (!rawHref || rawHref.startsWith('#') || rawHref.startsWith('javascript:')) return;

    const extUrl = isExternalHttpUrl(anchor.href);
    const isBlank = anchor.getAttribute('target') === '_blank';
    if (extUrl || (isBlank && /^https?:\/\//i.test(anchor.href))) {
      e.preventDefault();
      e.stopPropagation();
      invokeTauri("open_external_link", { url: anchor.href }, "open");
    }
  }, true);

  const origWindowOpen = window.open;
  window.open = function(url, target, features) {
    if (url && typeof url === 'string' && /^https?:\/\//i.test(url)) {
      invokeTauri("open_external_link", { url: url }, "open");
      return null;
    }
    return origWindowOpen ? origWindowOpen.call(window, url, target, features) : null;
  };

  let throttleTimer = null;
  function scheduleSync() {
    if (throttleTimer) return;
    throttleTimer = setTimeout(function() {
      throttleTimer = null;
      pushUnreadState();
    }, 500);
  }

  function attachObserver() {
    if (!document.documentElement) {
      setTimeout(attachObserver, 100);
      return;
    }
    pushUnreadState();
    const obs = new MutationObserver(scheduleSync);
    obs.observe(document.documentElement, {
      subtree: true,
      childList: true,
      characterData: true
    });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', attachObserver);
  } else {
    attachObserver();
  }
  window.addEventListener('focus', scheduleSync);
})();
"#;

fn main() {
    #[cfg(target_os = "windows")]
    {
        // Apply uniformly BEFORE Tauri creates the `toast` window so all WebViews (`toast`, `main`, `fmess`)
        // share identical CoreWebView2EnvironmentOptions (prevents HRESULT 0x8007139F ERROR_INVALID_STATE).
        if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").is_none() {
            std::env::set_var(
                "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
                "--disable-features=CalculateNativeWinOcclusion",
            );
        }
    }

    let _ = CHIME_WAV_BUFFER.get_or_init(build_zalo_chime_wav);
    let initial_prefs = load_saved_prefs();
    SOUND_ENABLED.store(initial_prefs.sound_enabled, Ordering::Relaxed);
    POPUP_ENABLED.store(initial_prefs.popup_enabled, Ordering::Relaxed);
    store_configured_server(initial_prefs.server_url.as_deref());

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_and_focus_main_window(app);
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        if shortcut.matches(Modifiers::ALT, Code::KeyZ)
                            || shortcut.matches(Modifiers::SUPER | Modifiers::SHIFT, Code::KeyZ)
                        {
                            toggle_main_window(app);
                        } else if shortcut.matches(Modifiers::ALT, Code::KeyM)
                            || shortcut.matches(Modifiers::SUPER | Modifiers::SHIFT, Code::KeyM)
                        {
                            fmess_bridge::toggle_personal_messenger_window(app);
                        }
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            get_desktop_prefs,
            set_desktop_prefs,
            set_server_url,
            connect_to_server,
            open_server_picker,
            sync_unread_badge,
            notify_incoming_message,
            open_external_link,
            dismiss_toast,
            activate_from_toast,
            open_personal_messenger,
            get_desktop_app_info,
            install_desktop_update,
            send_personal_messenger_reply,
            sync_personal_fb_account,
            sync_personal_fb_messages
        ])
        .setup(move |app| {
            let app_handle_for_evt = app.handle().clone();
            app.listen("aio:bridge", move |event| {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(event.payload()) {
                    let action = val.get("action").and_then(|v| v.as_str()).unwrap_or("");
                    match action {
                        "notify" => {
                            let sender = val
                                .get("sender")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Khách hàng");
                            let preview = val
                                .get("preview")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Bạn có tin nhắn mới");
                            let conv_id =
                                val.get("convId").and_then(|v| v.as_str()).unwrap_or("");
                            let avatar_url =
                                val.get("avatarUrl").and_then(|v| v.as_str()).unwrap_or("");
                            let play_sound = val.get("playSound").and_then(|v| v.as_bool());
                            let show_popup = val.get("showPopup").and_then(|v| v.as_bool());
                            handle_incoming_notification(
                                &app_handle_for_evt,
                                sender,
                                preview,
                                conv_id,
                                avatar_url,
                                play_sound,
                                show_popup,
                            );
                        }
                        "set_prefs" => {
                            let s = val
                                .get("soundEnabled")
                                .and_then(|v| v.as_bool())
                                .unwrap_or_else(|| SOUND_ENABLED.load(Ordering::Relaxed));
                            let p = val
                                .get("popupEnabled")
                                .and_then(|v| v.as_bool())
                                .unwrap_or_else(|| POPUP_ENABLED.load(Ordering::Relaxed));
                            SOUND_ENABLED.store(s, Ordering::Relaxed);
                            POPUP_ENABLED.store(p, Ordering::Relaxed);
                            let prefs = DesktopPrefs {
                                sound_enabled: s,
                                popup_enabled: p,
                                server_url: get_configured_server_url(),
                            };
                            save_prefs_to_disk(&prefs);
                            update_tray_menu_labels(&app_handle_for_evt, &prefs);
                        }
                        "switch_server" => {
                            navigate_to_server_picker(&app_handle_for_evt);
                        }
                        "unread" => {
                            if let Some(c) = val.get("count").and_then(|v| v.as_u64()) {
                                handle_unread_update(&app_handle_for_evt, c as u32);
                            }
                        }
                        "open" => {
                            if let Some(u) = val.get("url").and_then(|v| v.as_str()) {
                                let _ = open_external_url_safe(u);
                            }
                        }
                        _ => {}
                    }
                }
            });

            let app_handle_for_nav = app.handle().clone();
            let main_title = format!(
                "Banana Chat Cockpit — Multi-Channel Chat CRM ({})",
                HOTKEY_ZALO_LABEL
            );
            let main_window = WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::App("index.html".into()),
            )
            .title(&main_title)
            .inner_size(1280.0, 820.0)
            .min_inner_size(420.0, 600.0)
            .center()
            .resizable(true)
            .decorations(true)
            .initialization_script(DESKTOP_BRIDGE_SCRIPT)
                .on_navigation(move |url| {
                let host = url.host_str().unwrap_or("");
                let scheme = url.scheme();

                if host.eq_ignore_ascii_case("banana-switch-server.local") {
                    let h = app_handle_for_nav.clone();
                    std::thread::spawn(move || {
                        navigate_to_server_picker(&h);
                    });
                    return false;
                }

                if scheme == "tauri" || scheme == "about" || is_allowed_crm_host(host) {
                    return true;
                }

                // Allow embedded iframe widgets (Google Maps embed, OpenStreetMap, YouTube/Vimeo embed, Zalo CDN)
                // so macOS WKWebView subframe redirects NEVER auto-launch external Chrome on conversation load!
                // Explicit user clicks on <a target="_blank"> are already routed to Chrome via DESKTOP_BRIDGE_SCRIPT.
                let path_lc = url.path().to_ascii_lowercase();
                let query_lc = url.query().unwrap_or("").to_ascii_lowercase();
                let host_lc = host.to_ascii_lowercase();
                let is_embedded_widget = query_lc.contains("output=embed")
                    || path_lc.contains("/maps/embed")
                    || path_lc.starts_with("/embed/")
                    || host_lc == "maps.google.com"
                    || host_lc.ends_with(".openstreetmap.org")
                    || host_lc == "www.youtube-nocookie.com"
                    || host_lc == "player.vimeo.com"
                    || host_lc.ends_with(".zdn.vn")
                    || host_lc.ends_with(".zadn.vn");
                if is_embedded_widget {
                    return true;
                }

                if scheme == "http" || scheme == "https" {
                    let _ = open_external_url_safe(url.as_str());
                    return false;
                }

                false
            })
            .build()?;

            if let Ok(mut init_url) = main_window.url() {
                init_url.set_path("/index.html");
                init_url.set_query(Some("pick=1"));
                let _ = LAUNCHER_PICKER_URL.set(init_url);
            }

            #[cfg(not(target_os = "macos"))]
            let _ = main_window.set_icon(render_chat_tray_icon(0));

            let show_label = format!("🍌 Mở Bàn Trực Banana Chat ({})", HOTKEY_ZALO_LABEL);
            let show_item = MenuItem::with_id(
                app,
                "show_chat",
                &show_label,
                true,
                None::<&str>,
            )?;
            let fmess_label = format!("📘 Mở Messenger Cá nhân — E2EE & Nghe gọi ({})", HOTKEY_FMESS_LABEL);
            let open_fmess_item = MenuItem::with_id(
                app,
                "open_fmess",
                &fmess_label,
                true,
                None::<&str>,
            )?;
            let toggle_sound_item = MenuItem::with_id(
                app,
                "toggle_sound",
                sound_menu_label(initial_prefs.sound_enabled),
                true,
                None::<&str>,
            )?;
            let toggle_popup_item = MenuItem::with_id(
                app,
                "toggle_popup",
                popup_menu_label(initial_prefs.popup_enabled),
                true,
                None::<&str>,
            )?;
            let test_notify_item = MenuItem::with_id(
                app,
                "test_notify",
                "🔊 Nghe thử chuông & Xem thử thông báo",
                true,
                None::<&str>,
            )?;
            let reload_item = MenuItem::with_id(
                app,
                "reload_chat",
                "🔄 Kết nối lại máy chủ",
                true,
                None::<&str>,
            )?;
            let switch_server_item = MenuItem::with_id(
                app,
                "switch_server",
                server_menu_label(initial_prefs.server_url.as_deref()),
                true,
                None::<&str>,
            )?;
            let sep1 = PredefinedMenuItem::separator(app)?;
            let open_banana_os = MenuItem::with_id(
                app,
                "open_banana_os",
                "🚀 Mở Banana-OS (banana.deta.vn)",
                true,
                None::<&str>,
            )?;
            let sep2 = PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(
                app,
                "quit_app",
                "❌ Thoát hoàn toàn",
                true,
                None::<&str>,
            )?;

            let tray_menu = Menu::with_items(
                app,
                &[
                    &show_item,
                    &open_fmess_item,
                    &toggle_sound_item,
                    &toggle_popup_item,
                    &test_notify_item,
                    &reload_item,
                    &switch_server_item,
                    &sep1,
                    &open_banana_os,
                    &sep2,
                    &quit_item,
                ],
            )?;

            app.manage(TrayMenuHandles {
                sound_item: toggle_sound_item.clone(),
                popup_item: toggle_popup_item.clone(),
                server_item: switch_server_item.clone(),
            });

            let init_tooltip = format!("Banana Chat — Đang trực tuyến ({})", HOTKEY_ZALO_LABEL);
            #[cfg(target_os = "macos")]
            let left_click_menu = true;
            #[cfg(not(target_os = "macos"))]
            let left_click_menu = false;

            let _tray = TrayIconBuilder::with_id(TRAY_ID)
                .icon(render_chat_tray_icon(0))
                .tooltip(&init_tooltip)
                .menu(&tray_menu)
                .show_menu_on_left_click(left_click_menu)
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "show_chat" => {
                        show_and_focus_main_window(app);
                    }
                    "open_fmess" => {
                        fmess_bridge::open_or_focus_personal_messenger(app);
                    }
                    "toggle_sound" => {
                        let prev = SOUND_ENABLED.fetch_xor(true, Ordering::Relaxed);
                        let now_enabled = !prev;
                        let prefs = DesktopPrefs {
                            sound_enabled: now_enabled,
                            popup_enabled: POPUP_ENABLED.load(Ordering::Relaxed),
                            server_url: get_configured_server_url(),
                        };
                        save_prefs_to_disk(&prefs);
                        update_tray_menu_labels(app, &prefs);
                        push_prefs_to_webview(app, &prefs);
                        if now_enabled {
                            play_zalo_chime_native();
                        }
                    }
                    "toggle_popup" => {
                        let prev = POPUP_ENABLED.fetch_xor(true, Ordering::Relaxed);
                        let now_enabled = !prev;
                        let prefs = DesktopPrefs {
                            sound_enabled: SOUND_ENABLED.load(Ordering::Relaxed),
                            popup_enabled: now_enabled,
                            server_url: get_configured_server_url(),
                        };
                        save_prefs_to_disk(&prefs);
                        update_tray_menu_labels(app, &prefs);
                        push_prefs_to_webview(app, &prefs);
                    }
                    "test_notify" => {
                        handle_incoming_notification(
                            app,
                            "Khách hàng Banana Chat",
                            "Chuông báo & Popup thông báo Banana Chat đã hoạt động!",
                            "",
                            "",
                            Some(SOUND_ENABLED.load(Ordering::Relaxed)),
                            Some(POPUP_ENABLED.load(Ordering::Relaxed)),
                        );
                    }
                    "reload_chat" => {
                        if let Some(base) = get_configured_server_url() {
                            if let Some(window) = app.get_webview_window("main") {
                                if let Ok(target) = tauri::Url::parse(&format!("{}/chat", base.trim_end_matches('/'))) {
                                    let _ = window.navigate(target);
                                }
                            }
                            show_and_focus_main_window(app);
                        } else {
                            navigate_to_server_picker(app);
                        }
                    }
                    "switch_server" => {
                        navigate_to_server_picker(app);
                    }
                    "open_banana_os" => {
                        let _ = open_external_url_safe(BANANA_OS_URL);
                    }
                    "quit_app" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    #[cfg(not(target_os = "macos"))]
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_and_focus_main_window(tray.app_handle());
                    }
                    #[cfg(target_os = "macos")]
                    let _ = (tray, event);
                })
                .build(app)?;

            let shortcut = Shortcut::new(Some(Modifiers::ALT), Code::KeyZ);
            let _ = app.global_shortcut().register(shortcut);
            let fmess_shortcut = Shortcut::new(Some(Modifiers::ALT), Code::KeyM);
            let _ = app.global_shortcut().register(fmess_shortcut);

            #[cfg(target_os = "macos")]
            {
                let mac_z = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyZ);
                let _ = app.global_shortcut().register(mac_z);
                let mac_m = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyM);
                let _ = app.global_shortcut().register(mac_m);
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            let lbl = window.label();
            if lbl == "main" || fmess_bridge::is_fmess_profile_window(lbl) {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building Banana Chat Desktop application")
        .run(|app_handle, event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = event {
                show_and_focus_main_window(app_handle);
            }
            #[cfg(not(target_os = "macos"))]
            let _ = (app_handle, event);
        });
}
