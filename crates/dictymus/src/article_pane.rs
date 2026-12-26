use crate::tabs::DictionaryTab;
use dictymus_core::braille;
use dictymus_core::normalize::SearchKey;
use patois::t;

/// Render the article for the lemma of filtered-row `row` into the WebView.
pub fn render_row(tab: &DictionaryTab, row: usize) {
	let filtered = tab.filtered.borrow();
	let Some(&row) = filtered.get(row) else { return };
	let word_idx = tab.dict.row_lemma(row);
	tab.current.set(Some(word_idx));
	// TRANSLATORS: Fallback page title when the entry has no headword
	let title = tab.dict.words().get(word_idx).cloned().unwrap_or_else(|| t("Article"));
	drop(filtered);
	// Render a readable message rather than a blank page — real page content,
	// so a screen reader arrowing into the article reads it.
	let html = tab
		.dict
		.article_html(word_idx)
		// TRANSLATORS: Shown in the article pane when the entry has no content
		.unwrap_or_else(|| format!("<p>{}</p>", t("Article unavailable.")));
	let (title, html) = if tab.braille.get() {
		(
			braille::to_ascii_braille(&title, tab.language),
			braille::braille_html(&html, tab.language),
		)
	} else {
		(title, html)
	};
	let page = wrap_html(&html, &title);
	*tab.article_html.borrow_mut() = page;
	tab.article.load_url("assets:///article");
}

/// Navigate within the tab to the given word (used for bword:// cross-refs).
pub fn navigate_to(tab: &DictionaryTab, word: &str) {
	// The pointed key first, then its letters alone.
	let key = SearchKey::new(word);
	let keys = tab.dict.search_keys();
	let found = keys.iter().position(|k| k.starts_with(&key)).or_else(|| {
		let letters = key.unpointed();
		keys.iter().position(|k| k.starts_with(&letters))
	});
	let Some(word_idx) = found else {
		// The announced word follows the tab's display mode.
		let shown = if tab.braille.get() {
			braille::to_ascii_braille(word, tab.language)
		} else {
			word.to_string()
		};
		crate::accessibility::announce_status(
			tab.frame,
			tab.announcer,
			// TRANSLATORS: Announced when a cross-reference target is not in the dictionary; the placeholder is the word
			&t("Not found: {}").replace("{}", &shown),
		);
		return;
	};

	// Only the lemma left behind joins the history; the field shows the
	// target uncommitted. Widget focus stays in the article.
	if let Some(current) = tab.current.get() {
		crate::search_history::push(tab, current);
	}
	tab.search_text.change_value(&tab.display_word(word_idx));
	crate::search_field::apply_filter(tab, Some(word_idx));
}

pub const ARTICLE_CSS: &str = "\
@font-face { font-family:'SBL BibLit'; src:url('SBL_BLit.ttf') format('truetype'); }
body { font-family:'SBL BibLit',serif; font-size:14pt; margin:8px; }
a { color:#2a6bbf; text-decoration:underline; cursor:pointer; }
ol { padding-left:1.4em; } li { margin:.2em 0; }
b, strong { font-weight:bold; } i, em { font-style:italic; }";

/// JS injected into every article page.
///
/// Besides the bword cross-ref click handler, this forwards menu-accelerator
/// keystrokes (Ctrl+O / Ctrl+F4 / Ctrl+L / Ctrl+Q / F1) to the host. The WebView2 control
/// swallows keyboard input when it has focus, so wx's accelerator table never
/// sees these chords — we catch them in JS and post the target menu id back,
/// where `process_menu_command` runs the same handler the menu does.
///
/// Everything goes over the single `bword` channel: the wxWidgets Edge backend
/// only honours the first registered script-message handler, so a second
/// `window.*` object never exists. Menu commands are tagged with a `menu:`
/// prefix; bare strings are cross-ref words.
pub fn article_js() -> String {
	use crate::menu::ids;
	format!(
		"\
document.addEventListener('click',function(e){{
  var a=e.target.closest('[data-ref-word]');
  if(a){{ e.preventDefault(); window.bword.postMessage(a.getAttribute('data-ref-word')); }}
}});
document.addEventListener('keydown',function(e){{
  if(e.altKey||e.shiftKey||e.metaKey) return;
  var id=0, k=e.key.toLowerCase();
  if(!e.ctrlKey){{ if(e.key==='F1') id={help}; }}
  else if(e.key==='F4') id={close};
  else if(k==='o') id={open};
  else if(k==='l') id={licenses};
  else if(k==='q') id={exit};
  if(id){{ e.preventDefault(); window.bword.postMessage('menu:'+id); }}
}});
// The SBL face finishes loading ~15ms after the first paint, but on a
// re-navigation WebView2 doesn't repaint already-laid-out text, so the glyphs
// stay in the serif fallback even though the face is loaded and the computed
// font-family is correct. Only tearing the body out of the render tree and
// rebuilding it forces WebView2 to re-shape the text against the now-loaded
// face — sub-property nudges (font-family, letter-spacing) just get repainted
// with the cached fallback glyph run. So toggle display off/on, forcing a
// synchronous relayout in between via offsetHeight. Because paint happens on
// the next frame (after we have already restored display), the hidden state is
// computed but never painted, so there is no visible flicker.
if(document.fonts && document.fonts.ready){{
  document.fonts.ready.then(function(){{
    var b=document.body; if(!b) return;
    b.style.display='none';
    void b.offsetHeight;
    b.style.display='';
  }});
}}",
		close = ids::CLOSE,
		open = ids::OPEN,
		licenses = ids::LICENSES,
		exit = ids::EXIT,
		help = ids::VIEW_HELP,
	)
}

pub fn wrap_html(body: &str, title: &str) -> String {
	let title = title.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
	format!(
		r#"<!DOCTYPE html><html><head><meta charset="utf-8"><title>{title}</title><link rel="stylesheet" href="style.css"></head><body>{body}<script src="script.js"></script></body></html>"#
	)
}
