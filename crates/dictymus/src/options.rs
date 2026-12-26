use dictymus_core::config::AppConfig;
use dictymus_core::forms::Row;
use patois::t;
use std::cell::RefCell;
use std::rc::Rc;
use wxdragon::id::{ID_CANCEL, ID_OK};
use wxdragon::prelude::*;

use crate::tabs::TabManager;
use crate::translation_manager::TranslationManager;

const DIALOG_PADDING: i32 = 5;

/// Modal Options dialog. On OK the shared config is updated and saved
/// immediately; a language change is applied to the running process (new
/// widgets pick it up) and announced as fully effective after a restart. A
/// braille toggle re-renders the open tabs right away, and turning inflected
/// forms on or off searches them again.
pub fn show_options(
	parent: &Frame,
	config: &Rc<RefCell<AppConfig>>,
	tabs: &Rc<RefCell<TabManager>>,
) {
	// TRANSLATORS: Title of the Options dialog
	let dialog = Dialog::builder(parent, &t("Options")).build();

	// TRANSLATORS: Label of the language selector in the Options dialog
	let language_label_text = t("&Language:");
	let language_label = StaticText::builder(&dialog).with_label(&language_label_text).build();
	let language_combo = Choice::builder(&dialog).build();
	// TRANSLATORS: First entry of the language selector: follow the Windows display language
	language_combo.append(&t("System default"));
	let mut language_codes = vec![String::new()];
	let languages = TranslationManager::instance().lock().unwrap().available_languages();
	language_codes.extend(patois::wx::populate_language_choice(&language_combo, &languages));
	#[cfg(target_os = "macos")]
	language_combo
		.set_accessibility_label(language_label_text.replace('&', "").trim_end_matches(':').trim());
	let current_language = config.borrow().language.clone();
	let language_index =
		language_codes.iter().position(|code| code == &current_language).unwrap_or(0);
	language_combo.set_selection(u32::try_from(language_index).unwrap_or(0));

	#[cfg(any(windows, target_os = "macos"))]
	let updates_check = {
		let check = CheckBox::builder(&dialog)
			// TRANSLATORS: Option in the Options dialog
			.with_label(&t("Check for &updates on startup"))
			.build();
		check.set_value(config.borrow().check_for_updates_on_startup);
		check
	};
	#[cfg(any(windows, target_os = "macos"))]
	let channel_codes = ["stable", "dev"];
	#[cfg(any(windows, target_os = "macos"))]
	let (channel_label, channel_combo) = {
		// TRANSLATORS: Label of the update channel selector in the Options dialog
		let channel_label_text = t("Update &channel:");
		let label = StaticText::builder(&dialog).with_label(&channel_label_text).build();
		let combo = Choice::builder(&dialog).build();
		// TRANSLATORS: Update channel entry: tagged releases only
		combo.append(&t("Stable"));
		// TRANSLATORS: Update channel entry: rolling development builds
		combo.append(&t("Development"));
		#[cfg(target_os = "macos")]
		combo.set_accessibility_label(
			channel_label_text.replace('&', "").trim_end_matches(':').trim(),
		);
		let current = config.borrow().update_channel.clone();
		let index = channel_codes.iter().position(|code| *code == current).unwrap_or(0);
		combo.set_selection(u32::try_from(index).unwrap_or(0));
		(label, combo)
	};

	let forms_check = CheckBox::builder(&dialog)
		// TRANSLATORS: Option in the Options dialog; a search then also lists conjugated and declined forms
		.with_label(&t("Show inflected &forms in the list"))
		.build();
	forms_check.set_value(config.borrow().show_forms);

	// TRANSLATORS: Group label in the Options dialog around braille display settings
	let braille_group_label = t("Braille");
	let braille_sizer =
		StaticBoxSizerBuilder::new_with_label(Orientation::Vertical, &dialog, &braille_group_label)
			.build();
	// TRANSLATORS: Option in the Options dialog; shows Hebrew script as ASCII braille
	let hebrew_braille_label = t("Show Hebrew as ASCII &braille");
	// Fall back to the dialog as parent if the sizer has no StaticBox —
	// degrades the group label rather than crashing.
	let hebrew_braille_check = match braille_sizer.get_static_box() {
		Some(braille_box) => {
			CheckBox::builder(&braille_box).with_label(&hebrew_braille_label).build()
		}
		None => CheckBox::builder(&dialog).with_label(&hebrew_braille_label).build(),
	};
	hebrew_braille_check.set_value(config.borrow().braille_languages.iter().any(|l| l == "he"));
	braille_sizer.add(&hebrew_braille_check, 0, SizerFlag::All, DIALOG_PADDING);

	// TRANSLATORS: Label for the confirmation button
	let ok_button = Button::builder(&dialog).with_id(ID_OK).with_label(&t("OK")).build();
	// TRANSLATORS: Label for the cancellation button
	let cancel_label = t("Cancel");
	let cancel_button =
		Button::builder(&dialog).with_id(ID_CANCEL).with_label(&cancel_label).build();
	dialog.set_escape_id(ID_CANCEL);
	dialog.set_affirmative_id(ID_OK);
	ok_button.set_default();

	let content_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let language_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	language_sizer.add(
		&language_label,
		0,
		SizerFlag::AlignCenterVertical | SizerFlag::Right,
		DIALOG_PADDING,
	);
	language_sizer.add(&language_combo, 0, SizerFlag::AlignCenterVertical, 0);
	content_sizer.add_sizer(&language_sizer, 0, SizerFlag::All, DIALOG_PADDING);
	#[cfg(any(windows, target_os = "macos"))]
	{
		content_sizer.add(&updates_check, 0, SizerFlag::All, DIALOG_PADDING);
		let channel_sizer = BoxSizer::builder(Orientation::Horizontal).build();
		channel_sizer.add(
			&channel_label,
			0,
			SizerFlag::AlignCenterVertical | SizerFlag::Right,
			DIALOG_PADDING,
		);
		channel_sizer.add(&channel_combo, 0, SizerFlag::AlignCenterVertical, 0);
		content_sizer.add_sizer(&channel_sizer, 0, SizerFlag::All, DIALOG_PADDING);
	}
	content_sizer.add(&forms_check, 0, SizerFlag::All, DIALOG_PADDING);
	content_sizer.add_sizer(&braille_sizer, 0, SizerFlag::Expand | SizerFlag::All, DIALOG_PADDING);
	let button_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	button_sizer.add_stretch_spacer(1);
	button_sizer.add(&ok_button, 0, SizerFlag::All, DIALOG_PADDING);
	button_sizer.add(&cancel_button, 0, SizerFlag::All, DIALOG_PADDING);
	content_sizer.add_sizer(&button_sizer, 0, SizerFlag::Expand, 0);
	dialog.set_sizer_and_fit(content_sizer, true);
	dialog.centre();

	if dialog.show_modal() != ID_OK {
		return;
	}

	let new_language = patois::wx::resolve_language_choice(&language_combo, &language_codes)
		.unwrap_or_else(|| current_language.clone());
	let language_changed = new_language != current_language;
	let hebrew_braille = hebrew_braille_check.is_checked();
	let show_forms = forms_check.is_checked();
	let (braille_changed, forms_changed, save_result) = {
		let mut cfg = config.borrow_mut();
		cfg.language = new_language.clone();
		#[cfg(any(windows, target_os = "macos"))]
		{
			cfg.check_for_updates_on_startup = updates_check.is_checked();
			let index = channel_combo
				.get_selection()
				.and_then(|index| usize::try_from(index).ok())
				.unwrap_or(0);
			cfg.update_channel = channel_codes.get(index).copied().unwrap_or("stable").to_string();
		}
		let braille_changed = hebrew_braille != cfg.braille_languages.iter().any(|l| l == "he");
		if braille_changed {
			if hebrew_braille {
				cfg.braille_languages.push("he".to_string());
			} else {
				cfg.braille_languages.retain(|l| l != "he");
			}
		}
		let forms_changed = show_forms != cfg.show_forms;
		cfg.show_forms = show_forms;
		(braille_changed, forms_changed, cfg.save())
	};
	if braille_changed {
		apply_braille_to_tabs(config, tabs);
	}
	if forms_changed {
		apply_forms_to_tabs(show_forms, tabs);
	}
	if let Err(e) = save_result {
		tracing::error!("settings save failed: {e}");
		crate::dialogs::show_error(
			parent,
			// TRANSLATORS: Error dialog text; the placeholder is the underlying error
			&t("Could not save settings: {}").replace("{}", &e.to_string()),
		);
	}
	if language_changed {
		apply_language(&new_language);
		// TRANSLATORS: Shown after changing the language in the Options dialog
		let message = t("The language change will take full effect after you restart Dictymus.");
		MessageDialog::builder(parent, &message, "Dictymus")
			.with_style(
				MessageDialogStyle::OK
					| MessageDialogStyle::IconInformation
					| MessageDialogStyle::Centre,
			)
			.build()
			.show_modal();
	}
}

/// Re-derive every open tab's braille flag and re-render the ones that
/// flipped: reset the search (a stale query means nothing in the other input
/// mode), repopulate explicitly — `change_value` fires no text event, and
/// an empty-to-empty clear would fire none either way — and rebuild the
/// history dropdown in the new display form.
fn apply_braille_to_tabs(config: &Rc<RefCell<AppConfig>>, tabs: &Rc<RefCell<TabManager>>) {
	let languages = config.borrow().braille_languages.clone();
	for tab in &tabs.borrow().tabs {
		let was = tab.braille.get();
		tab.apply_braille(&languages);
		if tab.braille.get() != was {
			tab.search_text.change_value("");
			*tab.filtered.borrow_mut() = (0..tab.dict.word_count()).map(Row::Lemma).collect();
			crate::lemma_list::repopulate(tab);
			crate::search_history::sync_items(tab);
		}
	}
}

/// Repeat the search of every open tab with or without inflected forms. The
/// lemma on screen stays selected if it is still listed.
fn apply_forms_to_tabs(show_forms: bool, tabs: &Rc<RefCell<TabManager>>) {
	for tab in &tabs.borrow().tabs {
		tab.show_forms.set(show_forms);
		if tab.dict.has_forms() {
			crate::search_field::apply_filter(tab, tab.current.get());
		}
	}
}

/// Activate `code`, resolving the empty "follow the system" setting to the
/// system language (or English when that language isn't shipped).
fn apply_language(code: &str) {
	let mut translations = TranslationManager::instance().lock().unwrap();
	if code.is_empty() {
		let raw = patois::LanguageManager::system_language();
		let sys = raw.split('_').next().unwrap_or(&raw).to_string();
		let code = if translations.is_language_available(&sys) { sys } else { "en".to_string() };
		translations.set_language(&code);
	} else {
		translations.set_language(code);
	}
}
