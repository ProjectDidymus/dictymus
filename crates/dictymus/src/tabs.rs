use crate::search_text::{self, SearchText};
use dictymus_core::braille;
use dictymus_core::config::AppConfig;
use dictymus_core::dictionary::DictHandle;
use dictymus_core::forms::Row;
use dictymus_core::history::History;
use patois::t;
use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::{Rc, Weak};
use wxdragon::event::WebViewEvents;
use wxdragon::prelude::*;
use wxdragon::widgets::webview::WebView;

/// Width of the list pane.
const LIST_WIDTH: i32 = 300;
/// Width of the list pane in a dictionary with inflected forms.
const FORMS_LIST_WIDTH: i32 = 560;
const WORD_WIDTH: i32 = 140;
const PARSING_WIDTH: i32 = 240;

/// Per-tab ASCII braille forms of the lemma list, as the list shows them.
pub struct BrailleCache {
	pub display: Vec<String>,
}

pub struct DictionaryTab {
	pub panel: Panel,
	pub search: ComboBox,
	pub search_text: SearchText,
	pub list: ListCtrl,
	pub article: WebView,
	pub dict: Rc<DictHandle>,
	pub language: &'static str,
	pub filtered: RefCell<Vec<Row>>,
	pub frame: Frame,
	pub announcer: StaticText,
	pub article_html: RefCell<String>,
	/// Whether this tab shows its script as ASCII braille. Hot callbacks read
	/// this cell; `apply_braille` derives it from the config.
	pub braille: Cell<bool>,
	pub braille_words: RefCell<Option<BrailleCache>>,
	/// Whether a search lists inflected forms along with the lemmas.
	pub show_forms: Cell<bool>,
	/// Lemmas visited in this tab, most recent first; the search combo's
	/// dropdown items mirror it.
	pub history: RefCell<History>,
	/// Word index of the article on screen, once one has been rendered.
	pub current: Cell<Option<usize>>,
	/// Result count of the last filter run, for the "n results" announcement.
	pub result_count: Cell<usize>,
}

impl DictionaryTab {
	/// The lemma at `idx` as the tab shows it: ASCII braille in braille mode,
	/// the dictionary's own script otherwise.
	pub fn display_word(&self, idx: usize) -> String {
		if self.braille.get()
			&& let Some(cache) = self.braille_words.borrow().as_ref()
		{
			return cache.display.get(idx).cloned().unwrap_or_default();
		}
		self.dict.words().get(idx).cloned().unwrap_or_default()
	}

	/// The text of `row` in the list's column `col`: the word, and for a form
	/// its lemma and parsings.
	fn cell_text(&self, row: Row, col: i32) -> String {
		match (row, col) {
			(Row::Lemma(idx), 0) => self.display_word(idx),
			(Row::Form(_), 0) => self.display_text(self.dict.row_word(row)),
			(Row::Form(_), 1) => self.display_word(self.dict.row_lemma(row)),
			(Row::Form(_), 2) => self.display_text(&self.dict.row_parsings(row).join("; ")),
			_ => String::new(),
		}
	}

	/// `text` as ASCII braille in braille mode, unchanged otherwise.
	fn display_text(&self, text: &str) -> String {
		if self.braille.get() {
			braille::to_ascii_braille(text, self.language)
		} else {
			text.to_string()
		}
	}

	/// Derive the braille flag from the configured languages; build the lemma
	/// cache when the mode turns on and drop it when the mode turns off.
	/// Built here, on toggle — never inside the paint-driven list callback,
	/// which must stay cheap.
	pub fn apply_braille(&self, braille_languages: &[String]) {
		let on = braille_languages.iter().any(|l| l == self.language)
			&& braille::supported(self.language);
		self.braille.set(on);
		if !on {
			*self.braille_words.borrow_mut() = None;
		} else if self.braille_words.borrow().is_none() {
			let display: Vec<String> = self
				.dict
				.words()
				.iter()
				.map(|w| braille::to_ascii_braille(w, self.language))
				.collect();
			*self.braille_words.borrow_mut() = Some(BrailleCache { display });
		}
	}
}

// Proves tabs are actually freed after close; guards against reintroducing
// the Rc-cycle leak that kept closed tabs (and their WebViews) alive.
#[cfg(debug_assertions)]
impl Drop for DictionaryTab {
	fn drop(&mut self) {
		tracing::debug!("DictionaryTab dropped: {}", self.dict.title());
	}
}

/// Why opening a dictionary failed, as far as callers care: a missing
/// license (which they may offer to fix) or anything else, already
/// flattened to a display string.
pub enum OpenFailure {
	LicenseMissing { dict_name: String },
	Other(String),
}

impl OpenFailure {
	/// The non-interactive error message for this failure.
	pub fn into_message(self) -> String {
		match self {
			OpenFailure::LicenseMissing { dict_name } => {
				// TRANSLATORS: Error dialog text for a protected dictionary without an installed license; the placeholder is the dictionary name
				t("{} requires a license. Use File → Licenses... to import your license file.")
					.replace("{}", &dict_name)
			}
			OpenFailure::Other(message) => message,
		}
	}
}

pub struct TabManager {
	pub notebook: Notebook,
	pub tabs: Vec<Rc<DictionaryTab>>,
	pub base_font: Font,
	pub announcer: StaticText,
	pub frame: Frame,
	pub config: Rc<RefCell<AppConfig>>,
}

impl TabManager {
	pub fn new(
		notebook: Notebook,
		base_font: Font,
		announcer: StaticText,
		frame: Frame,
		config: Rc<RefCell<AppConfig>>,
	) -> Self {
		Self { notebook, tabs: Vec::new(), base_font, announcer, frame, config }
	}

	pub fn build_tab_panel(&self, dict: Rc<DictHandle>) -> Rc<DictionaryTab> {
		let language = dict.language();
		let (panel, (search, search_text), list, article) = self.build_layout(dict.has_forms());
		// Screen readers announce a page (not a bare "panel") on Ctrl+Tab.
		panel.set_accessibility_label(dict.title());
		#[cfg(target_os = "windows")]
		panel.set_accessibility_role(wxdragon::accessible::AccRole::PropertyPage);
		let filtered: Vec<Row> = (0..dict.word_count()).map(Row::Lemma).collect();
		let rc = Rc::new(DictionaryTab {
			panel,
			search,
			search_text,
			list,
			article,
			dict,
			language,
			frame: self.frame,
			announcer: self.announcer,
			filtered: RefCell::new(filtered),
			article_html: RefCell::new(String::new()),
			braille: Cell::new(false),
			braille_words: RefCell::new(None),
			show_forms: Cell::new(self.config.borrow().show_forms),
			history: RefCell::new(History::default()),
			current: Cell::new(None),
			result_count: Cell::new(usize::MAX),
		});
		rc.apply_braille(&self.config.borrow().braille_languages);
		Self::register_asset_handler(&rc);
		Self::wire_events(&rc);
		rc
	}

	/// Create the tab's widgets and sizers; with `forms`, the list has columns
	/// for the lemma and parsing of a form.
	fn build_layout(&self, forms: bool) -> (Panel, (ComboBox, SearchText), ListCtrl, WebView) {
		let panel = Panel::builder(&self.notebook).build();

		// TRANSLATORS: Label of the search field
		let search_label = StaticText::builder(&panel).with_label(&t("Search")).build();
		let (search, search_text) = search_text::build(&panel, &self.base_font);

		let splitter = SplitterWindow::builder(&panel).build();

		let list_panel = Panel::builder(&splitter).build();
		// TRANSLATORS: Label of the list of dictionary entries
		let list_label = StaticText::builder(&list_panel).with_label(&t("Lemmas")).build();
		let list = ListCtrl::builder(&list_panel)
			.with_style(ListCtrlStyle::Report | ListCtrlStyle::SingleSel | ListCtrlStyle::Virtual)
			.build();
		// TRANSLATORS: Header of a column in the list of dictionary entries: the headword
		let lemma_header = t("Lemma");
		if forms {
			// TRANSLATORS: Header of a column in the list of dictionary entries: a headword or an inflected form
			list.insert_column(0, &t("Word"), ListColumnFormat::Left, WORD_WIDTH);
			list.insert_column(1, &lemma_header, ListColumnFormat::Left, WORD_WIDTH);
			// TRANSLATORS: Header of a column in the list of dictionary entries: the grammatical analysis of an inflected form
			list.insert_column(2, &t("Parsing"), ListColumnFormat::Left, PARSING_WIDTH);
		} else {
			list.insert_column(0, &lemma_header, ListColumnFormat::Left, -1);
		}
		list.set_font(&self.base_font);
		let list_sizer = BoxSizer::builder(Orientation::Vertical).build();
		list_sizer.add(
			&list_label,
			0,
			SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
			4,
		);
		list_sizer.add(&list, 1, SizerFlag::Expand | SizerFlag::All, 4);
		list_panel.set_sizer(list_sizer, true);

		let article_panel = Panel::builder(&splitter).build();
		// TRANSLATORS: Group label around the dictionary article pane
		let article_label = t("Article");
		let article_sizer = StaticBoxSizerBuilder::new_with_label(
			Orientation::Vertical,
			&article_panel,
			&article_label,
		)
		.build();
		// Fall back to the plain panel as parent if the sizer has no StaticBox
		// — degrades the group label rather than crashing.
		let article = match article_sizer.get_static_box() {
			Some(article_box) => {
				WebView::builder(&article_box).with_url(Some("about:blank".to_string())).build()
			}
			None => {
				WebView::builder(&article_panel).with_url(Some("about:blank".to_string())).build()
			}
		};
		article_sizer.add(&article, 1, SizerFlag::Expand | SizerFlag::All, 4);
		article_panel.set_sizer(article_sizer, true);

		let list_width = if forms { FORMS_LIST_WIDTH } else { LIST_WIDTH };
		splitter.split_vertically(&list_panel, &article_panel, list_width);

		let sizer = BoxSizer::builder(Orientation::Vertical).build();
		sizer.add(
			&search_label,
			0,
			SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
			4,
		);
		sizer.add(
			&search,
			0,
			SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom,
			4,
		);
		sizer.add(&splitter, 1, SizerFlag::Expand | SizerFlag::All, 0);
		panel.set_sizer(sizer, true);

		(panel, (search, search_text), list, article)
	}

	// All callbacks capture Weak: TabManager::tabs is the single strong
	// owner, so a callback firing during the deferred-destroy window after
	// close_tab() upgrades to None and bails instead of touching a dying
	// widget.

	/// Serve the WebView's `assets` scheme: bundled font, CSS, JS, and the
	/// current article body.
	fn register_asset_handler(rc: &Rc<DictionaryTab>) {
		let tab_for_assets: Weak<DictionaryTab> = Rc::downgrade(rc);
		rc.article.register_handler("assets", move |uri| {
			use wxdragon::widgets::webview::WebViewHandlerResponse;
			if uri.ends_with("/SBL_BLit.ttf") {
				Some(WebViewHandlerResponse {
					data: crate::fonts::FONT_BYTES.to_vec(),
					mime_type: Some("font/truetype".to_string()),
				})
			} else if uri.ends_with("/style.css") {
				Some(WebViewHandlerResponse {
					data: crate::article_pane::ARTICLE_CSS.as_bytes().to_vec(),
					mime_type: Some("text/css".to_string()),
				})
			} else if uri.ends_with("/script.js") {
				Some(WebViewHandlerResponse {
					data: crate::article_pane::article_js().into_bytes(),
					mime_type: Some("text/javascript".to_string()),
				})
			} else if uri.ends_with("/article") {
				let tab = tab_for_assets.upgrade()?;
				let data = tab.article_html.borrow().as_bytes().to_vec();
				Some(WebViewHandlerResponse {
					data,
					mime_type: Some("text/html; charset=utf-8".to_string()),
				})
			} else {
				None
			}
		});
	}

	/// Wire search filtering, list selection, and bword cross-ref handling.
	fn wire_events(rc: &Rc<DictionaryTab>) {
		crate::search_field::wire(rc);
		let tab_for_virt = Rc::downgrade(rc);
		rc.list.set_virtual_text_callback(move |row, col| {
			let Some(tab) = tab_for_virt.upgrade() else { return String::new() };
			let filtered = tab.filtered.borrow();
			let Some(&row) = filtered.get(row as usize) else { return String::new() };
			tab.cell_text(row, col)
		});
		let tab_for_sel = Rc::downgrade(rc);
		rc.list.on_item_selected(move |event| {
			let Some(tab) = tab_for_sel.upgrade() else { return };
			let row = event.get_item_index();
			if row >= 0 {
				crate::article_pane::render_row(&tab, row as usize);
			}
		});
		let tab_for_act = Rc::downgrade(rc);
		rc.list.on_item_activated(move |_event| {
			let Some(tab) = tab_for_act.upgrade() else { return };
			crate::search_history::commit(&tab);
		});
		rc.article.add_script_message_handler("bword");
		let tab_for_msg = Rc::downgrade(rc);
		rc.article.on_script_message_received(move |event| {
			let Some(tab) = tab_for_msg.upgrade() else { return };
			let Some(msg) = event.get_string() else { return };
			// A `menu:<id>` message is a forwarded accelerator (the WebView
			// swallows the chord); bare strings are bword cross-ref words.
			if let Some(rest) = msg.strip_prefix("menu:") {
				if let Ok(menu_id) = rest.parse::<i32>() {
					// Post (queue) rather than process: we are inside the
					// WebView's own script-message callback, and the CLOSE
					// command tears down this very WebView. Synchronous
					// teardown mid-dispatch crashes the app; queueing lets the
					// callback return first.
					tab.frame.post_menu_command(menu_id);
				}
				return;
			}
			crate::article_pane::navigate_to(&tab, &msg);
		});
	}

	pub fn open_dictionary(&mut self, path: &Path) -> Result<Rc<DictionaryTab>, OpenFailure> {
		tracing::debug!("opening dictionary: {}", path.display());
		let dict =
			Rc::new(DictHandle::open(path, &crate::licensing::license_pubkey()).map_err(|e| {
				match e {
					dictymus_core::dictionary::OpenError::LicenseMissing { dict_name } => {
						OpenFailure::LicenseMissing { dict_name }
					}
					e => OpenFailure::Other(
						// TRANSLATORS: Error dialog text; first placeholder is the file path, second the underlying error
						t("Cannot open {}: {}")
							.replacen("{}", &path.display().to_string(), 1)
							.replacen("{}", &e.to_string(), 1),
					),
				}
			})?);
		let title = dict.title().to_string();
		let tab = self.build_tab_panel(dict);
		self.notebook.add_page(&tab.panel, &title, true, None);
		crate::lemma_list::repopulate(&tab);
		tab.search.set_focus();
		self.tabs.push(Rc::clone(&tab));
		tracing::info!(title, "dictionary tab opened");
		Ok(tab)
	}

	/// Close the tab at `index`: detach the page, drop the strong Rc, then
	/// destroy the panel (deferred by wx). Ordering matters: the strong Rc
	/// must be gone before destruction runs so Weak callbacks bail out.
	pub fn close_tab(&mut self, index: usize) {
		let Some(tab) = self.tabs.get(index) else { return };
		let title = tab.dict.title().to_string();
		let panel = tab.panel;
		self.notebook.remove_page(index);
		self.tabs.remove(index);
		panel.destroy();
		// Never leave focus on a destroyed window: land in the new current
		// tab's search field (immediate focus event for screen readers), or
		// the notebook when no tabs remain.
		let sel = self.notebook.selection();
		if let Some(next) = (sel >= 0).then(|| self.tabs.get(sel as usize)).flatten() {
			next.search.set_focus();
		} else {
			self.notebook.set_focus();
		}
		crate::accessibility::announce_status(
			self.frame,
			self.announcer,
			// TRANSLATORS: Announced after closing a tab; the placeholder is the dictionary title
			&t("Closed {}").replace("{}", &title),
		);
	}
}
