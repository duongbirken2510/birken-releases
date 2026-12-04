fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&[
                "sync_unread_badge",
                "notify_incoming_message",
                "dismiss_toast",
                "activate_from_toast",
                "open_external_link",
                "get_desktop_prefs",
                "set_desktop_prefs",
                "set_server_url",
                "open_server_picker",
                "connect_to_server",
                "open_personal_messenger",
                "send_personal_messenger_reply",
                "sync_personal_fb_account",
                "sync_personal_fb_messages",
                "get_desktop_app_info",
                "install_desktop_update",
            ]),
        ),
    )
    .expect("failed to run tauri-build");
}
