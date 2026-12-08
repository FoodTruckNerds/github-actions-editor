use app_essentials::{AppEssentialsConfig, AppEssentialsManager, UpdatesDiagnosticsSnapshot};
use iced::widget::{button, checkbox, column, container, row, scrollable, text, vertical_space};
use iced::{Alignment, Element, Length};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

static ESSENTIALS: OnceLock<Arc<AppEssentialsManager>> = OnceLock::new();
static AUTH_STATUS: OnceLock<Mutex<Option<String>>> = OnceLock::new();

pub fn essentials() -> Arc<AppEssentialsManager> {
    ESSENTIALS
        .get_or_init(|| {
            Arc::new(AppEssentialsManager::new(AppEssentialsConfig {
                app_id: "github-actions-editor".to_string(),
                app_name: "GitHub Actions Editor".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                build_id: Some(env!("CARGO_PKG_VERSION").to_string()),
                commit_sha: option_env!("GITHUB_SHA").map(str::to_string),
                repo_slug: "dev-centr/github-actions-editor".to_string(),
                feed_url: None,
                toolkit: "Rust + Iced 0.13".to_string(),
                winget_id: None,
                ms_store_url: None,
                homebrew_cask: None,
                logs_dir: None,
                config_dir: None,
                data_dir: None,
                executable_path: None,
                daemon_status_provider: None,
                extra_fields_provider: Some(Arc::new(|| {
                    let mut map = BTreeMap::new();
                    let user = AUTH_STATUS
                        .get_or_init(|| Mutex::new(None))
                        .lock()
                        .ok()
                        .and_then(|g| g.clone());
                    map.insert(
                        "github_auth".to_string(),
                        user.map(|u| format!("authenticated ({u})"))
                            .unwrap_or_else(|| "signed out".to_string()),
                    );
                    map
                })),
                on_before_apply_update: None,
                on_request_quit: Some(Arc::new(|| std::process::exit(0))),
                quiet_installer_args: vec![],
                relaunch_after_install: true,
            }))
        })
        .clone()
}

pub fn sync_auth_status(username: Option<&str>) {
    if let Ok(mut guard) = AUTH_STATUS.get_or_init(|| Mutex::new(None)).lock() {
        *guard = username.map(str::to_string);
    }
}

pub fn settings_view<'a, M>(
    snap: &'a UpdatesDiagnosticsSnapshot,
    feedback: Option<&'a str>,
    on_check: M,
    on_install: M,
    on_open_release: M,
    on_toggle_auto: impl Fn(bool) -> M + 'a,
    on_copy_debug: M,
    on_export_dump: M,
    on_open_log: M,
    on_open_logs_dir: M,
    on_toggle_verbose: impl Fn(bool) -> M + 'a,
) -> Element<'a, M>
where
    M: Clone + 'a,
{
    let mut upd_btns = row![
        button(text("Check for updates").size(13)).on_press(on_check).padding([6, 12]),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if snap.can_apply {
        upd_btns = upd_btns.push(
            button(text("Install update & restart").size(13))
                .on_press(on_install)
                .padding([6, 12]),
        );
    }
    if snap.release_notes_url.is_some() {
        upd_btns = upd_btns.push(
            button(text("View release").size(13))
                .on_press(on_open_release)
                .padding([6, 12]),
        );
    }

    let card_updates = container(
        column![
            text("Version & Updates").size(16),
            text(format!(
                "v{}  |  build {}  |  channel: {}",
                snap.current_version, snap.build_id, snap.install_channel
            ))
            .size(13),
            text(&snap.status_message).size(12),
            upd_btns,
            checkbox("Check automatically on startup", snap.auto_check_enabled)
                .on_toggle(on_toggle_auto),
        ]
        .spacing(8),
    )
    .padding(14)
    .width(Length::Fill);

    let mut dbg_col = column![
        text("Debug Information").size(16),
        text(format!("OS / Arch: {} ({})", snap.os_version, snap.triplet)).size(12),
        text(format!("Toolkit: {}", snap.toolkit)).size(12),
        text(format!("Channel / Policy: {} / {}", snap.install_channel, snap.update_policy)).size(12),
        text(format!("Config Dir: {}", snap.config_dir)).size(12),
        container(text(&snap.debug_report_markdown).size(11))
            .padding(10)
            .width(Length::Fill),
        row![
            button(text("Copy debug info").size(13)).on_press(on_copy_debug).padding([6, 12]),
            button(text("Export debug dump...").size(13)).on_press(on_export_dump).padding([6, 12]),
        ]
        .spacing(8),
    ]
    .spacing(8);

    if let Some(msg) = feedback {
        dbg_col = dbg_col.push(text(msg).size(12));
    }

    let card_debug = container(dbg_col).padding(14).width(Length::Fill);

    let card_logs = container(
        column![
            text("Application Logs").size(16),
            text(format!("Active log file: {}", snap.log_file_path)).size(12),
            text(format!("Logs folder: {}", snap.logs_dir)).size(12),
            row![
                button(text("Open log file").size(13)).on_press(on_open_log).padding([6, 12]),
                button(text("Open logs folder").size(13)).on_press(on_open_logs_dir).padding([6, 12]),
            ]
            .spacing(8),
            checkbox("Debug logging (verbose)", snap.verbose_logging)
                .on_toggle(on_toggle_verbose),
        ]
        .spacing(8),
    )
    .padding(14)
    .width(Length::Fill);

    scrollable(
        column![
            text("Settings — Updates & Diagnostics").size(22),
            card_updates,
            card_debug,
            card_logs,
            vertical_space().height(12),
        ]
        .spacing(12)
        .padding(16),
    )
    .height(Length::Fill)
    .into()
}
