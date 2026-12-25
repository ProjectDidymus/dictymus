#![cfg_attr(not(test), windows_subsystem = "windows")]

patois::embed_domain!();
patois::embed_wx_translations!();

mod accessibility;
mod app;
mod article_pane;
mod dialogs;
mod fonts;
mod help;
mod ipc;
mod lemma_list;
mod license_manager;
mod licensing;
mod logging;
mod menu;
mod options;
mod search_field;
mod search_history;
mod search_text;
mod tabs;
mod translation_manager;
#[cfg(any(windows, target_os = "macos"))]
mod update;

use patois::t;

fn main() {
	// Register the translation domain and system locale before the config
	// loads, so config-load warnings already come out translated. The
	// wx-side catalog setup follows inside wxdragon::main once wx is up.
	patois::init_auto("dictymus");
	// Load config first so logging can honour its level, then init logging
	// before any UI work. The guard stays in this frame and outlives the
	// leaked App, so buffered log lines flush on exit.
	let (config, config_warning) = dictymus_core::config::AppConfig::load();
	let _guard = logging::init(&config.log_level);
	tracing::info!("dictymus starting");

	// Must run before wx initializes to take effect.
	#[cfg(target_os = "macos")]
	promote_unbundled_to_regular_app();

	// If wx itself failed to init there is no toolkit to show a dialog with;
	// the nonzero exit code is what scripts and smoke tests need.
	if let Err(e) = wxdragon::main(move |_| {
		{
			let mut translations =
				translation_manager::TranslationManager::instance().lock().unwrap();
			translations.initialize();
			if !config.language.is_empty() {
				translations.set_language(&config.language);
			}
		}
		let app = app::App::new(config.clone(), config_warning.clone());
		app.show();
		let app: &'static app::App = Box::leak(Box::new(app));
		app::store_app(app);
		if !ipc::start_server() {
			dialogs::show_error(
				&app.frame,
				// TRANSLATORS: Error shown at startup when the channel that lets Explorer reuse the running window cannot be created.
				&t(
					"Could not start the single-instance service. Opening dictionary files from Explorer will start a separate window.",
				),
			);
		}
		#[cfg(any(windows, target_os = "macos"))]
		if config.check_for_updates_on_startup
			&& std::env::var_os("DICTYMUS_NO_UPDATE_CHECK").is_none()
		{
			let channel = config.effective_update_channel();
			update::run_update_check(&app.frame, channel, true);
		}
	}) {
		tracing::error!("wxdragon init failed: {e}");
		eprintln!("dictymus: {e}"); // echo: visible if launched from a console
		std::process::exit(1);
	}
}

/// Binaries outside an app bundle (`cargo run` builds) count as background
/// processes of Terminal.app and get no menu bar; promote the process to a
/// regular foreground app. Inside a bundle macOS handles this itself.
#[cfg(target_os = "macos")]
fn promote_unbundled_to_regular_app() {
	use objc::{class, msg_send, runtime::Object, sel, sel_impl};

	let in_bundle = std::env::current_exe()
		.is_ok_and(|exe| exe.to_string_lossy().contains(".app/Contents/MacOS/"));
	if in_bundle {
		return;
	}
	// NSApplicationActivationPolicyRegular = 0.
	unsafe {
		let ns_app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
		let _: () = msg_send![ns_app, setActivationPolicy: 0_isize];
		let _: () = msg_send![ns_app, activateIgnoringOtherApps: true];
	}
}
