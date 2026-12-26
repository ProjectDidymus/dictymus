//! With inflected forms turned off in the config, the search finds lemmas
//! only.
//!
//! Drives the real GUI through UI Automation, so it needs an interactive
//! desktop. Run explicitly: `cargo test -p dictymus -- --ignored`
//!
#![cfg(target_os = "windows")]

mod common;

use uiautomation::controls::ControlType;

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn forms_are_not_listed_when_turned_off() {
	let app = common::launch_with(
		"forms-off",
		dictymus_core::testing::write_greek_forms,
		"language = \"en\"\nshow_forms = false\n",
	);
	common::wait_for_search_focus(app.pid);
	let search = common::search_field(app.pid);
	let list = common::find_widget(app.pid, ControlType::List, "Lemmas");

	common::type_query("logo");
	common::wait_for_selection(&list, &["λόγος"]);
	common::wait_for_item_count(&list, 1);

	common::type_query("logwn");
	common::wait_for_value(&search, "λογων");
	common::wait_for_item_count(&list, 0);
}
