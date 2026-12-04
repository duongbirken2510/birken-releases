use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicU64, AtomicUsize, Ordering},
    Mutex, OnceLock,
};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{
    webview::{NewWindowFeatures, NewWindowResponse, PageLoadEvent, WebviewWindowBuilder},
    AppHandle, Manager, Url, WebviewUrl, Wry,
};

pub const FMESS_WINDOW_LABEL: &str = "fmess";
pub const FMESS_PROFILE_PREFIX: &str = "fmess-";
pub const FMESS_POPUP_PREFIX: &str = "popup-";
const MESSAGES_URL: &str = "https://www.facebook.com/messages/";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FbProfilesDiskMap {
    /// `fb_user_id` -> `profile_key` (`"default"` or `"uid-1000..."` / `"new-..."`)
    #[serde(default)]
    uid_to_profile: HashMap<String, String>,
    /// `profile_key` -> `fb_user_id`
    #[serde(default)]
    profile_to_uid: HashMap<String, String>,
}

static FB_PROFILES_STATE: OnceLock<Mutex<FbProfilesDiskMap>> = OnceLock::new();

fn app_storage_root() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            let dir = PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("vn.banana.chat.crm");
            let _ = std::fs::create_dir_all(&dir);
            return Some(dir);
        }
    }
    if let Some(local_appdata) = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("APPDATA")) {
        let dir = PathBuf::from(local_appdata).join("vn.banana.chat.crm");
        let _ = std::fs::create_dir_all(&dir);
        return Some(dir);
    }
    None
}

fn profiles_map_file() -> Option<PathBuf> {
    Some(app_storage_root()?.join("fb-profiles-map.json"))
}

fn load_profiles_map_from_disk() -> FbProfilesDiskMap {
    let Some(path) = profiles_map_file() else {
        return FbProfilesDiskMap::default();
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return FbProfilesDiskMap::default();
    };
    serde_json::from_str::<FbProfilesDiskMap>(&raw).unwrap_or_default()
}

fn save_profiles_map_to_disk(state: &FbProfilesDiskMap) {
    if let Some(path) = profiles_map_file() {
        if let Ok(json) = serde_json::to_string_pretty(state) {
            let _ = std::fs::write(path, json);
        }
    }
}

fn profiles_mutex() -> &'static Mutex<FbProfilesDiskMap> {
    FB_PROFILES_STATE.get_or_init(|| Mutex::new(load_profiles_map_from_disk()))
}

fn sanitize_profile_key(raw: &str) -> String {
    let s: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(48)
        .collect();
    if s.is_empty() {
        "default".to_string()
    } else {
        s
    }
}

pub fn is_fmess_profile_window(label: &str) -> bool {
    label == FMESS_WINDOW_LABEL || label.starts_with(FMESS_PROFILE_PREFIX)
}

fn profile_key_from_window_label(label: &str) -> Option<String> {
    if label == FMESS_WINDOW_LABEL {
        Some("default".to_string())
    } else if let Some(rest) = label.strip_prefix(FMESS_PROFILE_PREFIX) {
        Some(sanitize_profile_key(rest))
    } else {
        None
    }
}

pub fn window_label_for_profile_key(profile_key: &str) -> String {
    if profile_key == "default" {
        FMESS_WINDOW_LABEL.to_string()
    } else {
        format!("{}{}", FMESS_PROFILE_PREFIX, sanitize_profile_key(profile_key))
    }
}

fn data_directory_for_profile_key(profile_key: &str) -> Option<PathBuf> {
    if profile_key == "default" {
        return None; // Default window keeps root WebView storage so current primary session stays logged in
    }
    let dir = app_storage_root()?
        .join("fb-profiles")
        .join(sanitize_profile_key(profile_key));
    let _ = std::fs::create_dir_all(&dir);
    Some(dir)
}

/// Persistently binds `fb_user_id <-> profile_key` on disk whenever a Personal FB session loads `/messages/`.
/// If a profile window switched to a new FB user, unbinds the old UID so clicking the old UID will open its own clean profile!
pub fn register_fmess_window_owner(fb_user_id: &str, window_label: &str) {
    let uid = fb_user_id.trim().trim_start_matches("fbuser:");
    let Some(profile_key) = profile_key_from_window_label(window_label) else {
        return;
    };
    if uid.is_empty() {
        return;
    }

    let mut guard = profiles_mutex().lock().unwrap_or_else(|p| p.into_inner());
    let mut changed = false;

    if let Some(prev_uid) = guard.profile_to_uid.get(&profile_key).cloned() {
        if prev_uid != uid {
            if guard.uid_to_profile.get(&prev_uid).map(|s| s.as_str()) == Some(profile_key.as_str()) {
                guard.uid_to_profile.remove(&prev_uid);
            }
            changed = true;
        }
    }

    if guard.profile_to_uid.get(&profile_key).map(|s| s.as_str()) != Some(uid) {
        guard.profile_to_uid.insert(profile_key.clone(), uid.to_string());
        changed = true;
    }
    if guard.uid_to_profile.get(uid).map(|s| s.as_str()) != Some(profile_key.as_str()) {
        guard.uid_to_profile.insert(uid.to_string(), profile_key);
        changed = true;
    }

    if changed {
        save_profiles_map_to_disk(&guard);
    }
}

pub fn lookup_fmess_window_for_uid(fb_user_id: Option<&str>) -> Option<String> {
    let uid = fb_user_id?.trim().trim_start_matches("fbuser:");
    if uid.is_empty() {
        return None;
    }
    let guard = profiles_mutex().lock().unwrap_or_else(|p| p.into_inner());
    let profile_key = guard.uid_to_profile.get(uid)?;
    Some(window_label_for_profile_key(profile_key))
}

fn resolve_or_allocate_profile_key(slot: u32, fb_user_id: Option<&str>, force_new: bool) -> (String, String) {
    let clean_uid = fb_user_id
        .map(|s| s.trim().trim_start_matches("fbuser:"))
        .unwrap_or("");

    let mut guard = profiles_mutex().lock().unwrap_or_else(|p| p.into_inner());

    // 1. Explicit "Add brand-new Personal FB account" button (`force_new` or `slot >= 2` with empty UID)
    if force_new || (clean_uid.is_empty() && slot >= 2) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |d| d.as_secs());
        let key = format!("new-{}", now);
        let title = "📘 Thêm Nick Facebook Cá nhân mới (Hồ sơ Cookie & E2EE Độc Lập)".to_string();
        return (key, title);
    }

    // 2. Opening a SPECIFIC Personal FB account by UID (`100049319832441` Thắm Nguyễn, `61553019283972` Duong Phan, ...)
    if !clean_uid.is_empty() {
        if let Some(existing_key) = guard.uid_to_profile.get(clean_uid).cloned() {
            let owner_matches = guard
                .profile_to_uid
                .get(&existing_key)
                .map(|u| u == clean_uid)
                .unwrap_or(true);
            if owner_matches {
                let title = format!("📘 Messenger Cá nhân — UID {} (E2EE & Nghe gọi)", clean_uid);
                return (existing_key, title);
            }
        }

        // Not yet mapped on disk: if `"default"` has NO known owner yet AND no other UID claims `"default"`, let the very first clicked UID claim `"default"`;
        // OTHERWISE give this UID its own dedicated `uid-{clean_uid}` folder so two accounts NEVER share cookies!
        let default_owner = guard.profile_to_uid.get("default").cloned();
        let chosen_key = if default_owner.is_none() && guard.uid_to_profile.is_empty() {
            "default".to_string()
        } else {
            format!("uid-{}", sanitize_profile_key(clean_uid))
        };

        guard.uid_to_profile.insert(clean_uid.to_string(), chosen_key.clone());
        guard.profile_to_uid.insert(chosen_key.clone(), clean_uid.to_string());
        save_profiles_map_to_disk(&guard);

        let title = format!("📘 Messenger Cá nhân — UID {} (Hồ sơ độc lập)", clean_uid);
        return (chosen_key, title);
    }

    // 3. Generic `Alt+M` / primary Messenger button
    (
        "default".to_string(),
        "📘 Banana Messenger Cá nhân — E2EE & Nghe gọi (Alt+M)".to_string(),
    )
}

const APP_HOSTS: &[&str] = &[
    "messenger.com",
    "facebook.com",
    "facebook.net",
    "fbcdn.net",
    "fbsbx.com",
];

const LINK_SHIM_HOSTS: &[&str] = &["l.messenger.com", "l.facebook.com", "lm.facebook.com"];
const IN_APP_PATHS: &[&str] = &["/messages", "/messenger_media", "/groupcall", "/videocall"];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalFbIngestPayload {
    pub fb_user_id: String,
    #[serde(default)]
    pub account_name: Option<String>,
    #[serde(default)]
    pub account_avatar: Option<String>,
    #[serde(default)]
    pub messages: Vec<PersonalFbMessageItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalFbMessageItem {
    pub thread_id: String,
    #[serde(default)]
    pub thread_name: Option<String>,
    #[serde(default)]
    pub thread_avatar: Option<String>,
    #[serde(default)]
    pub is_group: Option<bool>,
    #[serde(default)]
    pub msg_id: Option<String>,
    #[serde(default)]
    pub sender_id: Option<String>,
    #[serde(default)]
    pub sender_name: Option<String>,
    #[serde(default)]
    pub sender_avatar: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub timestamp_ms: Option<u64>,
    #[serde(default)]
    pub is_self: Option<bool>,
}

fn messages_url() -> Url {
    Url::parse(MESSAGES_URL).expect("MESSAGES_URL must be valid")
}

fn is_facebook_feed(url: &Url) -> bool {
    matches!(
        url.host_str(),
        Some("www.facebook.com" | "facebook.com" | "web.facebook.com")
    ) && matches!(url.path(), "/" | "/home.php")
}

fn should_leave_feed(url: &Url) -> bool {
    static LAST_REDIRECT: AtomicU64 = AtomicU64::new(0);
    if !is_facebook_feed(url) {
        return false;
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let last = LAST_REDIRECT.swap(now, Ordering::Relaxed);
    now.saturating_sub(last) >= 5
}

fn unwrap_link_shim(url: &Url) -> Option<Url> {
    let host = url.host_str()?;
    if !LINK_SHIM_HOSTS.contains(&host) || url.path() != "/l.php" {
        return None;
    }
    let (_, target) = url.query_pairs().find(|(k, _)| k == "u")?;
    let mut parsed = Url::parse(&target)
        .ok()
        .filter(|u| matches!(u.scheme(), "http" | "https"))?;
    if parsed.query_pairs().any(|(k, _)| k == "fbclid") {
        let kept: Vec<(String, String)> = parsed
            .query_pairs()
            .filter(|(k, _)| k != "fbclid")
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        if kept.is_empty() {
            parsed.set_query(None);
        } else {
            parsed.query_pairs_mut().clear().extend_pairs(kept);
        }
    }
    Some(parsed)
}

fn opens_in_app(url: &Url) -> bool {
    if url.scheme() == "about" {
        return true;
    }
    if unwrap_link_shim(url).is_some() || !matches!(url.scheme(), "http" | "https") {
        return false;
    }
    let on_app_host = url.host_str().is_some_and(|host| {
        APP_HOSTS
            .iter()
            .any(|app_host| host == *app_host || host.ends_with(&format!(".{}", app_host)))
    });
    on_app_host && IN_APP_PATHS.iter().any(|p| url.path().starts_with(p))
}

fn allow_fb_navigation(url: &Url) -> bool {
    match url.scheme() {
        "http" | "https" => {
            if let Some(clean_ext) = unwrap_link_shim(url) {
                let _ = crate::open_external_url_safe(clean_ext.as_str());
                return false;
            }
            true
        }
        "about" | "blob" | "data" => true,
        _ => false,
    }
}

fn configure_fmess_webview<'a>(
    builder: WebviewWindowBuilder<'a, Wry, AppHandle>,
    app: &AppHandle,
) -> WebviewWindowBuilder<'a, Wry, AppHandle> {
    let popup_app = app.clone();
    builder
        .initialization_script(FMESS_INJECT_SCRIPT)
        .on_page_load(|window, payload| {
            if matches!(payload.event(), PageLoadEvent::Started) && should_leave_feed(payload.url())
            {
                let _ = window.navigate(messages_url());
            }
        })
        .on_navigation(|url| allow_fb_navigation(url))
        .on_new_window(move |url, features| open_call_or_media_popup(&popup_app, url, features))
        .disable_drag_drop_handler()
}

fn open_call_or_media_popup(
    app: &AppHandle,
    url: Url,
    features: NewWindowFeatures,
) -> NewWindowResponse<Wry> {
    if !opens_in_app(&url) {
        if let Some(unwrapped) = unwrap_link_shim(&url) {
            let _ = crate::open_external_url_safe(unwrapped.as_str());
        } else if matches!(url.scheme(), "http" | "https") {
            let _ = crate::open_external_url_safe(url.as_str());
        }
        return NewWindowResponse::Deny;
    }

    static NEXT_POPUP: AtomicUsize = AtomicUsize::new(1);
    let label = format!(
        "{}{}",
        FMESS_POPUP_PREFIX,
        NEXT_POPUP.fetch_add(1, Ordering::Relaxed)
    );
    let builder = WebviewWindowBuilder::new(app, &label, WebviewUrl::External(url))
        .title("Banana Messenger — Cuộc gọi & Đa phương tiện")
        .window_features(features);

    match configure_fmess_webview(builder, app).build() {
        Ok(window) => {
            let _ = window.set_icon(crate::render_chat_tray_icon(0));
            NewWindowResponse::Create { window }
        }
        Err(_) => NewWindowResponse::Deny,
    }
}

pub fn open_or_focus_personal_messenger(app: &AppHandle) {
    open_or_focus_personal_messenger_slot(app, 1, None, false);
}

pub fn open_or_focus_personal_messenger_slot(
    app: &AppHandle,
    slot: u32,
    fb_user_id: Option<&str>,
    force_new: bool,
) {
    let (profile_key, title) = resolve_or_allocate_profile_key(slot, fb_user_id, force_new);
    let label = window_label_for_profile_key(&profile_key);

    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.show();
        let _ = existing.unminimize();
        let _ = existing.set_focus();
        return;
    }

    // Spawn off the synchronous IPC/menu thread to prevent Windows WebView2 creation deadlock
    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(existing) = app_clone.get_webview_window(&label) {
            let _ = existing.show();
            let _ = existing.unminimize();
            let _ = existing.set_focus();
            return;
        }

        let mut builder = WebviewWindowBuilder::new(
            &app_clone,
            &label,
            WebviewUrl::External(messages_url()),
        )
        .title(&title)
        .inner_size(1120.0, 760.0)
        .min_inner_size(460.0, 560.0)
        .center()
        .resizable(true)
        .decorations(true);

        if let Some(profile_dir) = data_directory_for_profile_key(&profile_key) {
            builder = builder.data_directory(profile_dir);
        }

        if let Ok(win) = configure_fmess_webview(builder, &app_clone).build() {
            let _ = win.set_icon(crate::render_chat_tray_icon(0));
            let _ = win.show();
            let _ = win.set_focus();
        }
    });
}

pub fn toggle_personal_messenger_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(FMESS_WINDOW_LABEL) {
        let is_visible = win.is_visible().unwrap_or(false);
        let is_focused = win.is_focused().unwrap_or(false);
        let is_minimized = win.is_minimized().unwrap_or(false);
        if is_visible && is_focused && !is_minimized {
            let _ = win.hide();
            return;
        }
    }
    open_or_focus_personal_messenger(app);
}

pub fn focus_thread_in_personal_messenger(app: &AppHandle, thread_id: &str) {
    open_or_focus_personal_messenger(app);
    if let Some(win) = app.get_webview_window(FMESS_WINDOW_LABEL) {
        if let Ok(tid_json) = serde_json::to_string(thread_id) {
            let js = format!(
                "if(window.__bananaOpenThread)window.__bananaOpenThread({});",
                tid_json
            );
            let _ = win.eval(&js);
        }
    }
}

pub fn dispatch_reply_to_personal_messenger(
    app: &AppHandle,
    thread_id: &str,
    text: &str,
    fb_user_id: Option<&str>,
) -> bool {
    let target_label = lookup_fmess_window_for_uid(fb_user_id)
        .unwrap_or_else(|| FMESS_WINDOW_LABEL.to_string());

    let Some(win) = app.get_webview_window(&target_label) else {
        open_or_focus_personal_messenger_slot(app, 1, fb_user_id, false);
        return false;
    };
    let Ok(tid_json) = serde_json::to_string(thread_id) else {
        return false;
    };
    let Ok(txt_json) = serde_json::to_string(text) else {
        return false;
    };
    let js = format!(
        "if(window.__bananaFbReply)window.__bananaFbReply({},{});",
        tid_json, txt_json
    );
    win.eval(&js).is_ok()
}

/// FMess-inspired Initialization Script for `https://www.facebook.com/messages/`
/// - Enables E2EE WebRTC voice/video calls (`gkx[16078] = true`)
/// - Strips distracting Facebook top navigation chrome when viewing `/messages/`
/// - Hooks `CurrentUserInitialData`, `MWDesktopNotifications`, `LSDatabaseSingleton` (`ReQL`),
///   and `window.Notification` to relay Personal FB account & decrypted E2EE messages into Banana Chat CRM
/// - Exposes `window.__bananaOpenThread` & `window.__bananaFbReply` for 2-way CRM sync!
const FMESS_INJECT_SCRIPT: &str = r#"
(function() {
  if (window.__BANANA_FMESS_BRIDGE_V1__) return;
  window.__BANANA_FMESS_BRIDGE_V1__ = true;

  function invokeTauri(cmd, args) {
    try {
      const internals = window.__TAURI_INTERNALS__;
      if (internals && typeof internals.invoke === "function") {
        return internals.invoke(cmd, args || {}).catch(function() {});
      }
    } catch (e) {}
    return Promise.resolve();
  }

  // 1. Clean distraction-free Messenger UI chrome when on /messages/
  function injectCleanMessengerCss() {
    if (!document.documentElement || document.getElementById('banana-fmess-clean-css')) return;
    const style = document.createElement('style');
    style.id = 'banana-fmess-clean-css';
    style.textContent = `
      html[data-banana-on-messages="1"] div[role="banner"] {
        display: none !important;
      }
      html[data-banana-on-messages="1"] div[role="banner"] ~ div {
        top: 0 !important;
        min-height: 100vh !important;
      }
    `;
    (document.head || document.documentElement).appendChild(style);
  }

  function updateRouteAttr() {
    if (!document.documentElement) return;
    const onMsgs = /^\/messages(\/|$)/.test(window.location.pathname || '');
    document.documentElement.setAttribute('data-banana-on-messages', onMsgs ? '1' : '0');
    injectCleanMessengerCss();
  }

  setInterval(updateRouteAttr, 800);
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', updateRouteAttr);
  } else {
    updateRouteAttr();
  }

  // Helper to convert FB int64 array [high, low] or BigInt to string
  function int64ToStr(val) {
    if (val == null) return '';
    if (typeof val === 'string' || typeof val === 'number' || typeof val === 'bigint') {
      return String(val);
    }
    if (Array.isArray(val) && val.length === 2) {
      try {
        const hi = BigInt(val[0]) << 32n;
        const lo = BigInt(val[1] >>> 0);
        return (hi + lo).toString();
      } catch (e) {}
    }
    return String(val);
  }

  let cachedFbUser = { id: '', name: '', avatar: '' };
  let lastRegisteredKey = '';
  const pendingDetailsByMsgId = new Map();
  const seenMsgIds = new Set();

  function rememberMsg(id) {
    if (!id) return false;
    if (seenMsgIds.has(id)) return true;
    seenMsgIds.add(id);
    if (seenMsgIds.size > 400) {
      const first = seenMsgIds.values().next().value;
      if (first) seenMsgIds.delete(first);
    }
    return false;
  }

  // 2. Detect logged-in Personal Facebook Account (`CurrentUserInitialData`)
  async function syncCurrentAccount() {
    try {
      if (typeof window.require !== 'function') return;
      const user = window.require('CurrentUserInitialData');
      const uid = String((user && (user.USER_ID || user.ACCOUNT_ID)) || '').trim();
      if (!uid || uid === '0') return;
      const name = String((user && (user.NAME || user.SHORT_NAME)) || '').trim() || ('FB ' + uid.slice(-6));
      let avatar = cachedFbUser.avatar || '';

      try {
        const bannerImgs = document.querySelectorAll('[role="banner"] svg image');
        for (let i = 0; i < bannerImgs.length; i++) {
          if (!bannerImgs[i].closest('[role="dialog"]')) {
            const href = bannerImgs[i].getAttribute('xlink:href') || bannerImgs[i].getAttribute('href') || '';
            if (href) { avatar = href; break; }
          }
        }
      } catch (e) {}

      cachedFbUser = { id: uid, name: name, avatar: avatar };
      const key = uid + '|' + name + '|' + avatar;
      if (key !== lastRegisteredKey) {
        lastRegisteredKey = key;
        invokeTauri('sync_personal_fb_account', {
          fbUserId: uid,
          name: name,
          avatarUrl: avatar || null
        });
      }
    } catch (e) {}
  }

  setInterval(syncCurrentAccount, 4000);

  async function resolveLsMessageDetails(db, message) {
    try {
      const ReQL = window.require('ReQL');
      const first = function(table) {
        const keys = Array.prototype.slice.call(arguments, 1);
        const range = ReQL.fromTableAscending(table);
        return ReQL.firstAsync(range.getKeyRange.apply(range, keys));
      };
      const results = await Promise.all([
        first(db.tables.threads, message.threadKey),
        first(db.tables.contacts, message.senderId)
      ]);
      const thread = results[0];
      const contact = results[1];
      if (!thread) return null;
      let isGroup = false;
      try {
        isGroup = Boolean(window.require('LSMessagingThreadTypeUtil').isGroup(thread.threadType));
      } catch (e) {}
      return {
        threadId: int64ToStr(message.threadKey),
        senderId: int64ToStr(message.senderId),
        senderName: (contact && contact.name) ? String(contact.name) : '',
        senderAvatar: (contact && contact.profilePictureUrl) ? String(contact.profilePictureUrl) : '',
        threadName: thread.threadName ? String(thread.threadName) : ((contact && contact.name) ? String(contact.name) : ''),
        threadAvatar: thread.profilePictureUrl ? String(thread.profilePictureUrl) : ((contact && contact.profilePictureUrl) ? String(contact.profilePictureUrl) : ''),
        isGroup: isGroup,
        timestampMs: Number(int64ToStr(message.timestampMs)) || Date.now()
      };
    } catch (e) {
      return null;
    }
  }

  // 3. Patch Facebook's `window.__d` module loader (`gkx` WebRTC Call Gate 16078 + `MWDesktopNotifications`)
  const FORCED_GATES = { 16078: true };
  function installModuleHooks() {
    let realDefine = window.__d;
    function wrapDefine(fn) {
      if (!fn || fn.__bananaPatched) return fn;
      const wrapped = function(name, deps, factory, num) {
        if (name === 'gkx' || name === 'useHideNotificationsToasts' || name === 'MWDesktopNotifications') {
          const origFactory = factory;
          factory = function(g, r, i, a, m, e, d) {
            const ret = origFactory.apply(this, arguments);
            const exp = (m && m.exports) ? m.exports : e;
            try {
              if (name === 'gkx' && exp && typeof exp.default === 'function' && typeof exp.default.add === 'function') {
                const origGkx = exp.default;
                exp.default = Object.assign(function(id) {
                  return Object.prototype.hasOwnProperty.call(FORCED_GATES, id) ? FORCED_GATES[id] : origGkx(id);
                }, origGkx);
              } else if (name === 'useHideNotificationsToasts' && exp && typeof exp.default === 'function') {
                exp.default = function() { return true; };
              } else if (name === 'MWDesktopNotifications' && exp && typeof exp.triggerLocalNotification === 'function') {
                const origTrigger = exp.triggerLocalNotification;
                exp.triggerLocalNotification = function(db, message) {
                  try {
                    const mid = String((message && message.messageId) || '');
                    if (mid && db) {
                      const p = resolveLsMessageDetails(db, message);
                      pendingDetailsByMsgId.set(mid, p);
                      if (pendingDetailsByMsgId.size > 60) {
                        const oldest = pendingDetailsByMsgId.keys().next().value;
                        if (oldest) pendingDetailsByMsgId.delete(oldest);
                      }
                    }
                  } catch (err) {}
                  return origTrigger.apply(this, arguments);
                };
              }
            } catch (err) {}
            return ret;
          };
        }
        return fn.call(this, name, deps, factory, num);
      };
      wrapped.__bananaPatched = true;
      return wrapped;
    }

    if (typeof realDefine === 'function') {
      window.__d = wrapDefine(realDefine);
    } else {
      Object.defineProperty(window, '__d', {
        configurable: true,
        get: function() { return realDefine; },
        set: function(v) { realDefine = wrapDefine(v); }
      });
    }
  }
  installModuleHooks();

  // 4. Intercept Web Notification inside `facebook.com/messages` -> Relay to Banana Chat Native Toast + CRM Sync
  class BananaFMessNotification extends EventTarget {
    static get permission() { return 'granted'; }
    static set permission(_) {}
    static requestPermission(cb) {
      if (typeof cb === 'function') cb('granted');
      return Promise.resolve('granted');
    }
    constructor(title, options) {
      super();
      const opts = options || {};
      this.title = String(title || '');
      this.body = String(opts.body || '');
      this.tag = String(opts.tag || '');
      this.icon = String(opts.icon || '');
      this.onclick = null;

      const self = this;
      (async function() {
        await syncCurrentAccount();
        const mid = self.tag || ('fbn_' + Date.now() + '_' + Math.random().toString(36).slice(2, 7));
        if (rememberMsg(mid)) return;

        let details = null;
        if (self.tag && pendingDetailsByMsgId.has(self.tag)) {
          try {
            details = await Promise.race([
              pendingDetailsByMsgId.get(self.tag),
              new Promise(function(res) { setTimeout(function() { res(null); }, 1500); })
            ]);
          } catch (e) {}
        }

        const openMatch = (window.location.pathname || '').match(/^\/messages\/(?:e2ee\/)?t\/([^/]+)/);
        const threadId = (details && details.threadId) || (openMatch && openMatch[1]) || ('name_' + self.title.replace(/\s+/g, '_'));
        if (!cachedFbUser.id) return;

        const payload = {
          fbUserId: cachedFbUser.id,
          accountName: cachedFbUser.name || 'Facebook Cá nhân',
          accountAvatar: cachedFbUser.avatar || null,
          messages: [{
            threadId: threadId,
            threadName: (details && details.threadName) || self.title || 'Khách Facebook',
            threadAvatar: (details && details.threadAvatar) || self.icon || null,
            isGroup: Boolean(details && details.isGroup),
            msgId: mid,
            senderId: (details && details.senderId) || threadId,
            senderName: (details && details.senderName) || self.title || 'Khách Facebook',
            senderAvatar: (details && details.senderAvatar) || self.icon || null,
            text: self.body || '[Tin nhắn đa phương tiện]',
            timestampMs: (details && details.timestampMs) || Date.now(),
            isSelf: false
          }]
        };
        invokeTauri('sync_personal_fb_messages', { payloadJson: JSON.stringify(payload) });
      })();
    }
    close() {}
  }

  try {
    window.Notification = BananaFMessNotification;
  } catch (e) {}

  // 5. Capture outgoing Enter sends in active thread so replies typed directly in fmess also log to CRM
  document.addEventListener('keydown', function(ev) {
    if (ev.key !== 'Enter' || ev.shiftKey || ev.isComposing) return;
    const box = findComposer();
    if (!box || !box.contains(ev.target)) return;
    const text = (box.textContent || '').trim();
    if (!text) return;
    const m = (window.location.pathname || '').match(/^\/messages\/(?:e2ee\/)?t\/([^/]+)/);
    if (!m || !m[1] || !cachedFbUser.id) return;
    const threadId = m[1];
    const headerTitleEl = document.querySelector('[role="main"] h2, [role="main"] h1');
    const threadName = headerTitleEl ? (headerTitleEl.textContent || '').trim() : '';
    const mid = 'fb_self_' + Date.now() + '_' + Math.random().toString(36).slice(2, 6);
    rememberMsg(mid);
    setTimeout(function() {
      const payload = {
        fbUserId: cachedFbUser.id,
        accountName: cachedFbUser.name || 'Facebook Cá nhân',
        accountAvatar: cachedFbUser.avatar || null,
        messages: [{
          threadId: threadId,
          threadName: threadName || null,
          isGroup: false,
          msgId: mid,
          senderId: cachedFbUser.id,
          senderName: cachedFbUser.name || 'Tôi',
          text: text,
          timestampMs: Date.now(),
          isSelf: true
        }]
      };
      invokeTauri('sync_personal_fb_messages', { payloadJson: JSON.stringify(payload) });
    }, 180);
  }, true);

  // 6. Thread opener & CRM-to-Messenger E2EE Reply Automation (`18-notification-reply.js` pattern)
  function findChatLinks() {
    return Array.from(document.querySelectorAll('a[href*="/messages/"]'));
  }

  function findComposer() {
    return document.querySelector('[role="main"] [role="textbox"][contenteditable="true"]');
  }

  function waitFor(check, timeoutMs) {
    return new Promise(function(resolve) {
      const end = Date.now() + timeoutMs;
      function tick() {
        const v = check();
        if (v) { resolve(v); return; }
        if (Date.now() >= end) { resolve(null); return; }
        setTimeout(tick, 100);
      }
      tick();
    });
  }

  window.__bananaOpenThread = function(threadId) {
    if (!threadId) return;
    const clean = String(threadId).trim();
    const re = new RegExp('/t/' + clean.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '/?$');
    const link = findChatLinks().find(function(a) { return re.test(a.getAttribute('href') || ''); });
    if (link) {
      link.click();
      return;
    }
    window.history.pushState(null, '', '/messages/t/' + encodeURIComponent(clean) + '/');
    window.dispatchEvent(new PopStateEvent('popstate'));
  };

  let replyQueue = Promise.resolve();
  window.__bananaFbReply = function(threadId, text) {
    replyQueue = replyQueue.then(function() {
      return executeReply(String(threadId || '').trim(), String(text || ''));
    }).catch(function() {});
    return replyQueue;
  };

  async function executeReply(threadId, text) {
    if (!threadId || !text.trim()) return false;
    const escaped = threadId.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const inTargetChat = function() {
      return new RegExp('^/messages/(?:e2ee/)?t/' + escaped + '/?$').test(window.location.pathname || '');
    };
    const oldBox = findComposer();
    const needNav = !inTargetChat();
    if (needNav) {
      window.__bananaOpenThread(threadId);
    }
    const box = await waitFor(function() {
      const cur = findComposer();
      return inTargetChat() && (!needNav || cur !== oldBox) ? cur : null;
    }, 9000);
    if (!box) return false;
    box.focus();
    document.execCommand('insertText', false, text);
    const typed = await waitFor(function() { return (box.textContent || '').trim().length > 0; }, 1200);
    if (!typed) return false;
    box.dispatchEvent(new KeyboardEvent('keydown', {
      key: 'Enter',
      code: 'Enter',
      keyCode: 13,
      which: 13,
      bubbles: true,
      cancelable: true
    }));
    return true;
  }
})();
"#;
