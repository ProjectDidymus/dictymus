//! The text of the search field. On Windows it is a wordsmith text box inside
//! the combo box, where the caret stops at every code point; elsewhere it is
//! the combo box's own.

#[cfg(target_os = "windows")]
use wordsmith::text_box::TextBox;
use wxdragon::prelude::*;

#[derive(Clone, Copy)]
pub struct SearchText {
	#[cfg(target_os = "windows")]
	field: TextBox,
	#[cfg(not(target_os = "windows"))]
	field: ComboBox,
}

/// Create the search combo box and its text.
pub fn build(parent: &Panel, font: &Font) -> (ComboBox, SearchText) {
	#[cfg(target_os = "windows")]
	let style = ComboBoxStyle::ReadOnly;
	#[cfg(not(target_os = "windows"))]
	let style = ComboBoxStyle::Default | ComboBoxStyle::ProcessEnter;
	let combo = ComboBox::builder(parent).with_style(style).build();
	combo.set_font(font);
	#[cfg(target_os = "windows")]
	let field = TextBox::in_combo_box(&combo);
	#[cfg(target_os = "windows")]
	field.set_code_point_navigation(true);
	#[cfg(not(target_os = "windows"))]
	let field = combo;
	(combo, SearchText { field })
}

#[cfg(target_os = "windows")]
impl SearchText {
	pub fn value(&self) -> String {
		self.field.value()
	}

	/// Replace the text without calling the `on_text_changed` callback.
	pub fn change_value(&self, value: &str) {
		self.field.change_value(value);
	}

	/// Enter what `typed` returns for a typed key, given its character and
	/// whether Alt is down, or the character itself for None.
	pub fn on_char(&self, typed: impl Fn(Option<i32>, bool) -> Option<&'static str> + 'static) {
		// Alt with a letter never arrives as a typed character here.
		self.field.on_char(move |ch| typed(Some(ch as i32), false).map(String::from));
	}

	pub fn on_text_changed(&self, changed: impl Fn() + 'static) {
		self.field.on_text_changed(changed);
	}

	pub fn on_enter(&self, enter: impl Fn() + 'static) {
		self.field.on_enter(move || {
			enter();
			true
		});
	}
}

#[cfg(not(target_os = "windows"))]
impl SearchText {
	pub fn value(&self) -> String {
		self.field.get_value()
	}

	/// Replace the text without calling the `on_text_changed` callback.
	pub fn change_value(&self, value: &str) {
		self.field.change_value(value);
	}

	/// Enter what `typed` returns for a typed key, given its character and
	/// whether Alt is down, or the character itself for None.
	pub fn on_char(&self, typed: impl Fn(Option<i32>, bool) -> Option<&'static str> + 'static) {
		let field = self.field;
		self.field.on_char(move |event| {
			if let WindowEventData::Keyboard(kbd) = &event
				&& let Some(text) = typed(kbd.get_unicode_key(), kbd.alt_down())
			{
				field.write_text(text);
				kbd.event.skip(false);
				return;
			}
			event.skip(true);
		});
	}

	pub fn on_text_changed(&self, changed: impl Fn() + 'static) {
		self.field.on_text_updated(move |_event| changed());
	}

	pub fn on_enter(&self, enter: impl Fn() + 'static) {
		self.field.on_enter_pressed(move |event| {
			event.event.skip(false);
			enter();
		});
	}
}
