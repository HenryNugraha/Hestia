#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod importing;
mod integrations;
mod manifest_cli;
mod model;
mod overlay_preview;
mod overlay_protocol;
mod persistence;
#[cfg(feature = "profile")]
mod profiler;
mod protocol;
mod renderer;

use anyhow::Context;
use eframe::icon_data;
use egui::{pos2, vec2};
use mimalloc::MiMalloc;
use std::collections::HashSet;
use tracing_subscriber::{EnvFilter, fmt};

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

// Generate via terminal with:
// >hestia.exe --public-key
pub(crate) const UPDATE_MANIFEST_PUBLIC_KEY_BASE64: &str =
    "TIoMuHl5kBva4HJ9NbagA3vOR1L5jJFokESKJGPGah0=";

// Generate via terminal with:
// >hestia.exe --manifest
pub(crate) const UPDATE_MANIFEST_URL: &[&str] = &[
    "https://hestia.hnawc.com/manifest/v1/latest.json",
    "https://raw.githubusercontent.com/HenryNugraha/Hestia/main/manifest.json",
];

fn main() -> anyhow::Result<()> {
    let log_filter = EnvFilter::from_default_env().add_directive(
        "egui_winit::clipboard=off"
            .parse()
            .expect("valid log filter"),
    );
    let browser_link = protocol::browser_link_argument();
    let live_overlay = browser_link.is_none()
        && std::env::args_os().any(|arg| arg == overlay_protocol::OVERLAY_ARG);
    if live_overlay {
        let _ = fmt()
            .with_env_filter(log_filter)
            .with_writer(std::io::stderr)
            .try_init();
    } else {
        let _ = fmt().with_env_filter(log_filter).try_init();
    }

    #[cfg(feature = "profile")]
    profiler::init();

    if browser_link.is_none() {
        if manifest_cli::try_run()? {
            return Ok(());
        }
        if std::env::args_os().any(|arg| arg == "--overlay-preview") {
            return overlay_preview::run();
        }
        if live_overlay {
            return overlay_preview::run_live();
        }
    }
    {
        let default_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if std::thread::current().name() == Some("main") {
                integrations::xxmi_persist::release_synthetic_keys_for_shutdown();
            }
            default_hook(info);
        }));
    }
    let restarted = browser_link.is_none()
        && std::env::args_os().any(|arg| {
            arg == "--after-update"
                || arg == "--after-proxy-restart"
                || arg == "--after-elevated-restart"
        });
    let Some(open_hestia) = become_the_open_hestia(browser_link.as_deref(), restarted)? else {
        return Ok(());
    };

    let mut launch_args = std::env::args_os();
    let portable = if browser_link.is_none()
        && launch_args.any(|arg| arg == "--restore-from-overlay")
    {
        let state_path =
            std::path::PathBuf::from(launch_args.next().context("missing overlay profile path")?)
                .canonicalize()
                .context("could not open overlay profile")?;
        anyhow::ensure!(state_path.is_file(), "overlay profile must be a file");
        persistence::PortablePaths {
            history_db: state_path.with_extension("dat"),
            state_archive: state_path,
            state_source: None,
        }
    } else {
        persistence::PortablePaths::discover().context("failed to discover portable paths")?
    };
    portable.ensure_layout()?;
    if let Some(link) = &open_hestia.link {
        remember_link(&portable, link);
    }

    let state =
        persistence::load_app_state(&portable).context("failed to load portable app state")?;
    let mut state = state;
    if app::apply_staged_app_update_before_gui(&portable, &mut state, open_hestia.link.as_ref())
        .unwrap_or(false)
    {
        return Ok(());
    }
    if !cfg!(debug_assertions)
        && let Err(err) = protocol::register_link_handler()
    {
        tracing::warn!("1-click: could not register the hestia: link: {err:#}");
    }
    let one_click_inbox = std::sync::Arc::new(protocol::OneClickInbox::default());
    if let Some(link) = open_hestia.link {
        one_click_inbox.push(link);
    }
    let remember_paths = portable.clone();
    let one_click_listener = protocol::OneClickListener::start(
        std::sync::Arc::clone(&one_click_inbox),
        Box::new(move |link| {
            remember_link(&remember_paths, link);
        }),
        Box::new(app::wake_ui),
    );
    let one_click = app::OneClickStartup {
        inbox: one_click_inbox,
        listener: one_click_listener,
    };
    let feedback_survey_changed = state.prepare_feedback_survey_on_launch(model::feedback_survey());
    if state.show_whats_new
        || state.show_feedback_survey
        || state.preferences_need_save
        || feedback_survey_changed
    {
        persistence::save_app_state(&portable, &state)
            .context("failed to save normalized app preferences")?;
        state.preferences_need_save = false;
    }
    if app::HestiaApp::auto_detect_game_paths(&mut state) {
        persistence::save_app_state(&portable, &state)
            .context("failed to save auto-detected game paths")?;
    }
    let startup_path_scan_due = !state.startup_path_scan_completed;
    persistence::load_history(&portable, &mut state).context("failed to load persisted history")?;
    let selected_mods_root = state
        .last_selected_game_id
        .as_ref()
        .and_then(|id| state.games.iter().find(|g| g.definition.id == *id))
        .and_then(|g| g.mods_path(state.static_prefs.use_default_mods_path));
    let _ = persistence::cleanup_orphan_tmp_files(selected_mods_root.as_deref(), &HashSet::new());
    let icon_bytes = include_bytes!("asset/icon.png");
    let icon =
        icon_data::from_png_bytes(icon_bytes).context("failed to load app icon from icon.png")?;
    let custom_proxy = model::CustomProxyConfig::from_preferences(&state.static_prefs)
        .map_err(|err| anyhow::anyhow!("invalid custom proxy configuration: {err}"))?;
    let runtime_services =
        app::RuntimeServices::new(custom_proxy).context("failed to create runtime services")?;
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1540.0, 960.0])
        .with_min_inner_size(app::MAIN_WINDOW_MIN_SIZE)
        .with_decorations(false)
        .with_icon(icon)
        .with_title(overlay_protocol::MAIN_WINDOW_TITLE);
    if state.static_prefs.window_maximized {
        viewport = viewport.with_visible(false);
    } else {
        if let Some([x, y]) = state.static_prefs.window_pos {
            viewport = viewport.with_position(pos2(x, y));
        }
        if let Some([w, h]) = state.static_prefs.window_size {
            viewport = viewport.with_inner_size(vec2(w, h));
        }
    }
    let renderer_selection = renderer::select(&portable, state.static_prefs.renderer);
    let auto_renderer_label = renderer_selection.auto_label;
    let renderer_boot_unconfirmed = renderer_selection.breadcrumb_pending;
    let mut wgpu_setup = eframe::egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    wgpu_setup.instance_descriptor.backends = renderer_selection.backends;
    let renderer_gpu = renderer_selection.gpu;
    let display_pci = if renderer_gpu == renderer::GpuTarget::MatchDisplay {
        let pos = if state.static_prefs.window_maximized {
            None
        } else {
            state
                .static_prefs
                .window_pos
                .map(|[x, y]| (x as i32, y as i32))
        };
        renderer::display_pci_for_window(pos)
    } else {
        None
    };
    wgpu_setup.native_adapter_selector = Some(std::sync::Arc::new(
        move |adapters: &[eframe::wgpu::Adapter],
              _surface: Option<&eframe::wgpu::Surface>|
              -> Result<eframe::wgpu::Adapter, String> {
            renderer::pick_adapter(adapters, renderer_gpu, display_pci)
                .ok_or_else(|| "no compatible GPU adapter found".to_string())
        },
    ));
    let options = eframe::NativeOptions {
        viewport,
        persist_window: false,
        renderer: renderer_selection.renderer,
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration {
            wgpu_setup: eframe::egui_wgpu::WgpuSetup::CreateNew(wgpu_setup),
            ..Default::default()
        },
        #[cfg(windows)]
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::windows::EventLoopBuilderExtWindows;
            builder.with_msg_hook(integrations::xxmi_persist::key_message_hestia_sent);
        })),
        ..Default::default()
    };

    eframe::run_native(
        "Hestia",
        options,
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(app::HestiaApp::new(
                cc,
                portable.clone(),
                state,
                runtime_services,
                startup_path_scan_due,
                auto_renderer_label,
                renderer_boot_unconfirmed,
            )
            .with_one_click(one_click)))
        }),
    )
    .map_err(|err| anyhow::anyhow!(err.to_string()))
}

struct OpenHestia {
    _lock: Option<protocol::InstanceLock>,
    link: Option<protocol::OneClickLink>,
}

fn become_the_open_hestia(
    browser_link: Option<&str>,
    restarted: bool,
) -> anyhow::Result<Option<OpenHestia>> {
    if restarted {
        return Ok(Some(OpenHestia {
            _lock: protocol::InstanceLock::join_after_restart(),
            link: protocol::carried_link_argument(),
        }));
    }
    let link = match browser_link.map(protocol::OneClickLink::parse) {
        Some(None) => {
            let portable = persistence::PortablePaths::discover().ok();
            protocol::show_message(startup_text(portable.as_ref()).one_click_bad_link());
            return Ok(None);
        }
        parsed => parsed.flatten(),
    };
    match protocol::InstanceLock::acquire()? {
        protocol::LockAttempt::Acquired(lock) => Ok(Some(OpenHestia {
            _lock: Some(lock),
            link,
        })),
        protocol::LockAttempt::HeldElsewhere => {
            let Some(link) = link else {
                return Ok(None);
            };
            match protocol::hand_off(&link) {
                protocol::HandOff::Delivered => Ok(None),
                protocol::HandOff::TakeOver(lock) => Ok(Some(OpenHestia {
                    _lock: Some(lock),
                    link: Some(link),
                })),
                protocol::HandOff::Failed(failure) => {
                    remember_for_next_start(&link, &failure);
                    Ok(None)
                }
            }
        }
    }
}

fn remember_link(portable: &persistence::PortablePaths, link: &protocol::OneClickLink) -> bool {
    match persistence::remember_one_click_link(portable, &link.canonical()) {
        Ok(()) => true,
        Err(err) => {
            tracing::warn!("1-click: could not remember {}: {err:#}", link.canonical());
            false
        }
    }
}

fn remember_for_next_start(link: &protocol::OneClickLink, failure: &protocol::HandOffFailure) {
    let portable = persistence::PortablePaths::discover().ok();
    let text = startup_text(portable.as_ref());
    let remembered = portable
        .as_ref()
        .is_some_and(|portable| remember_link(portable, link));
    let reason = match failure {
        protocol::HandOffFailure::NoReply => text.one_click_no_reply().to_string(),
        protocol::HandOffFailure::OtherProgram(path) => {
            text.one_click_other_program(&path.display().to_string())
        }
        protocol::HandOffFailure::OlderHestia => text.one_click_older_hestia().to_string(),
        protocol::HandOffFailure::Refused => text.one_click_refused().to_string(),
    };
    tracing::warn!("1-click: {} was not handed over: {failure:?}", link.canonical());
    if remembered {
        protocol::show_message(&format!(
            "{reason}\n\n{}",
            text.one_click_offered_next_start()
        ));
    } else {
        protocol::show_message(&reason);
    }
}

fn startup_text(portable: Option<&persistence::PortablePaths>) -> app::TextCatalog {
    app::TextCatalog::new(portable.map_or_else(
        || model::AppLanguage::detect_system_supported().unwrap_or_default(),
        persistence::saved_language,
    ))
}
