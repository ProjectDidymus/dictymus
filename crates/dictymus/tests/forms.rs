//! Searching by an inflected form against the real GUI: the list shows the
//! form with its lemma and parsing, and Enter commits the lemma.
//!
//! Drives the real GUI through UI Automation, so it needs an interactive
//! desktop. Run explicitly: `cargo test -p dictymus -- --ignored`
//!
#![cfg(target_os = "windows")]

mod common;

use uiautomation::controls::ControlType;

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn a_form_is_listed_with_its_lemma_and_parsing() {
	let app = common::launch_with(
		"forms",
		dictymus_core::testing::write_greek_forms,
		"language = \"en\"\n",
	);
	common::wait_for_search_focus(app.pid);
	let search = common::search_field(app.pid);
	let list = common::find_widget(app.pid, ControlType::List, "Lemmas");

	common::type_query("logwn");
	common::wait_for_value(&search, "λογων");
	common::wait_for_selection(&list, &["λόγων"]);
	assert_eq!(common::selected_cells(&list), ["λόγων", "λόγος", "gen. plur."]);

	common::send_keys("{enter}");
	common::wait_for_value(&search, "λόγος");
	common::wait_for_selection(&list, &["λόγος"]);
	assert_eq!(common::selected_cells(&list)[0], "λόγος");
}
