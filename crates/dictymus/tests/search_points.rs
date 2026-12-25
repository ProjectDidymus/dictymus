//! Moving by code point in the search field against the real GUI: Left stops
//! at a vowel point by itself, and the point can be replaced.
//!
//! Drives the real GUI through UI Automation, so it needs an interactive
//! desktop. Run explicitly: `cargo test -p dictymus -- --ignored`
//!
#![cfg(target_os = "windows")]

mod common;

use uiautomation::controls::ControlType;

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn a_vowel_point_can_be_reached_and_replaced() {
	let app = common::launch_with(
		"search_points",
		dictymus_core::testing::write_hebrew,
		"language = \"en\"\n",
	);
	common::wait_for_search_focus(app.pid);
	let search = common::search_field(app.pid);
	let list = common::find_widget(app.pid, ControlType::List, "Lemmas");

	common::type_query("dber");
	common::wait_for_value(&search, "דב\u{5b6}ר");
	common::wait_for_item_count(&list, 2);

	common::arrow_left();
	common::wait_for_character(&search, "ר");
	common::arrow_left();
	common::wait_for_character(&search, "\u{5b6}");

	// `o` is a qamats.
	common::delete();
	common::wait_for_value(&search, "דבר");
	common::send_keys("o");
	common::wait_for_value(&search, "דב\u{5b8}ר");
	common::wait_for_selection(&list, &["דָּבָר"]);
}
