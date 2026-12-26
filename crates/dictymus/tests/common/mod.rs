//! Shared harness for UI Automation tests: launches the real binary against
//! a generated fixture with app data redirected to a temp dir, then drives
//! it through the `uiautomation` crate.

#![allow(dead_code)]

use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use uiautomation::UIAutomation;
use uiautomation::controls::ControlType;
use uiautomation::core::UIElement;
use uiautomation::inputs::Keyboard;
use uiautomation::types::TextUnit;
use windows::Win32::System::Com::{
	CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Accessibility::{
	CUIAutomation8, IUIAutomation5, IUIAutomationElement, IUIAutomationNotificationEventHandler,
	IUIAutomationNotificationEventHandler_Impl, NotificationKind, NotificationProcessing,
	TreeScope_Subtree, UIA_ProcessIdPropertyId,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
	INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
	KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, MapVirtualKeyW, SendInput, VIRTUAL_KEY, VK_DELETE, VK_DOWN,
	VK_LEFT, VK_UP,
};
use windows::core::{BSTR, Ref, implement};

pub struct App {
	pub child: Child,
	pub pid: u32,
	base: PathBuf,
}

impl App {
	/// All log lines the app wrote to its redirected data dir.
	pub fn logs(&self) -> String {
		let mut out = String::new();
		let Ok(entries) = std::fs::read_dir(self.base.join("data").join("logs")) else {
			return out;
		};
		for entry in entries.flatten() {
			out.push_str(&std::fs::read_to_string(entry.path()).unwrap_or_default());
		}
		out
	}

	/// Poll until the app exits; returns its exit status.
	pub fn wait_exit(&mut self, timeout: Duration) -> std::process::ExitStatus {
		let deadline = Instant::now() + timeout;
		loop {
			if let Some(status) = self.child.try_wait().expect("try_wait") {
				return status;
			}
			assert!(Instant::now() < deadline, "app did not exit within {timeout:?}");
			std::thread::sleep(Duration::from_millis(200));
		}
	}
}

impl Drop for App {
	fn drop(&mut self) {
		let _ = self.child.kill();
		let _ = self.child.wait();
		let _ = std::fs::remove_dir_all(&self.base);
	}
}

/// Launch the app with a generated Greek fixture; `test_name` keys the temp dir.
pub fn launch(test_name: &str) -> App {
	launch_with(test_name, dictymus_core::testing::write_greek, "language = \"en\"\n")
}

/// Launch the app against the fixture `write_fixture` produces, with the
/// given config file contents; `test_name` keys the temp dir. Configs should
/// pin `language = "en"`: the tests match widgets by their English
/// accessible names regardless of the machine's display language.
pub fn launch_with(
	test_name: &str,
	write_fixture: fn(&std::path::Path) -> PathBuf,
	config: &str,
) -> App {
	let base = std::env::temp_dir().join(format!("dictymus-ui-{test_name}-{}", std::process::id()));
	let ifo = write_fixture(&base.join("fixture"));
	let data_dir = base.join("data");
	std::fs::create_dir_all(&data_dir).expect("create data dir");
	std::fs::write(data_dir.join("config.toml"), config).expect("write config");
	let child = Command::new(env!("CARGO_BIN_EXE_dictymus"))
		.arg(&ifo)
		.env("DICTYMUS_NO_UPDATE_CHECK", "1")
		.env("DICTYMUS_DATA_DIR", &data_dir)
		.env("RUST_LOG", "dictymus=debug")
		.spawn()
		.expect("launch dictymus");
	let pid = child.id();
	App { child, pid, base }
}

fn automation() -> UIAutomation {
	UIAutomation::new().expect("UI Automation unavailable")
}

/// The app's focused element type and name, or None while another process
/// has focus or the window is not up yet. An element without a name goes by
/// that of its parent.
pub fn focused(pid: u32) -> Option<(ControlType, String)> {
	let automation = automation();
	let el = automation.get_focused_element().ok()?;
	if el.get_process_id().ok()? != pid {
		return None;
	}
	let mut name = el.get_name().ok()?;
	if name.is_empty() {
		let parent = automation.get_raw_view_walker().ok()?.get_parent(&el).ok()?;
		name = parent.get_name().ok()?;
	}
	Some((el.get_control_type().ok()?, name))
}

pub fn is_search_field(control_type: ControlType, name: &str) -> bool {
	control_type == ControlType::Edit && name == "Search"
}

/// Poll the focused element until `expected` matches it; panics on timeout.
pub fn wait_for_focus(
	pid: u32,
	timeout: Duration,
	expected: impl Fn(ControlType, &str) -> bool,
) -> (ControlType, String) {
	let deadline = Instant::now() + timeout;
	let mut last = focused(pid);
	loop {
		if let Some((control_type, name)) = last.as_ref()
			&& expected(*control_type, name)
		{
			return (*control_type, name.clone());
		}
		assert!(
			Instant::now() < deadline,
			"expected focus not reached within {timeout:?}; focused element: {last:?}"
		);
		std::thread::sleep(Duration::from_millis(500));
		last = focused(pid);
	}
}

/// Find a widget by control type and name, scoped to the app's window and
/// depth-limited to stay out of the WebView subtree.
pub fn find_widget(pid: u32, control_type: ControlType, name: &str) -> UIElement {
	let automation = automation();
	let root = automation.get_root_element().expect("desktop root");
	let window = automation
		.create_matcher()
		.from(root)
		.depth(2)
		.filter_fn(Box::new(move |e: &UIElement| Ok(e.get_process_id()? == pid)))
		.control_type(ControlType::Window)
		.timeout(10_000)
		.find_first()
		.expect("app window");
	automation
		.create_matcher()
		.from(window)
		.depth(7)
		.control_type(control_type)
		.name(name)
		.timeout(15_000)
		.find_first()
		.unwrap_or_else(|e| panic!("widget {control_type:?} \"{name}\" not found: {e}"))
}

/// The search field's text entry: the `Edit` inside the "Search" combo box.
/// Read its value through this element; type into it with `type_query`.
pub fn search_field(pid: u32) -> UIElement {
	let combo = find_widget(pid, ControlType::ComboBox, "Search");
	automation()
		.create_matcher()
		.from(combo)
		.depth(2)
		.control_type(ControlType::Edit)
		.timeout(15_000)
		.find_first()
		.unwrap_or_else(|e| panic!("edit inside the Search combo box not found: {e}"))
}

/// Poll the element's value until it reads `expected`; panics on timeout.
pub fn wait_for_value(element: &UIElement, expected: &str) {
	let deadline = Instant::now() + Duration::from_secs(10);
	loop {
		let current = value(element);
		if current == expected {
			return;
		}
		assert!(Instant::now() < deadline, "value stayed at {current:?}, expected {expected:?}");
		std::thread::sleep(Duration::from_millis(250));
	}
}

/// Poll the character at the element's caret until it reads `expected`;
/// panics on timeout.
pub fn wait_for_character(element: &UIElement, expected: &str) {
	let pattern: uiautomation::patterns::UITextPattern =
		element.get_pattern().expect("TextPattern");
	let deadline = Instant::now() + Duration::from_secs(10);
	loop {
		let caret = pattern.get_selection().expect("selection").remove(0);
		caret.expand_to_enclosing_unit(TextUnit::Character).expect("expand to a character");
		let current = caret.get_text(-1).expect("character");
		if current == expected {
			return;
		}
		assert!(
			Instant::now() < deadline,
			"character stayed at {current:?}, expected {expected:?}"
		);
		std::thread::sleep(Duration::from_millis(250));
	}
}

/// Poll the list's selected item names until they equal `expected`; panics
/// on timeout. The filter runs on the UI thread after a value change lands,
/// so the selection is never checked just once.
pub fn wait_for_selection(list: &UIElement, expected: &[&str]) {
	let deadline = Instant::now() + Duration::from_secs(10);
	loop {
		let selection: uiautomation::patterns::UISelectionPattern =
			list.get_pattern().expect("SelectionPattern");
		let names: Vec<String> = selection
			.get_selection()
			.expect("selection")
			.iter()
			.map(|item| item.get_name().expect("item name"))
			.collect();
		if names == expected {
			return;
		}
		assert!(Instant::now() < deadline, "selection stayed at {names:?}, expected {expected:?}");
		std::thread::sleep(Duration::from_millis(500));
	}
}

/// The text of each column of the list's selected row.
pub fn selected_cells(list: &UIElement) -> Vec<String> {
	let selection: uiautomation::patterns::UISelectionPattern =
		list.get_pattern().expect("SelectionPattern");
	let rows = selection.get_selection().expect("selection");
	let row = rows.first().expect("a selected row");
	let walker = automation().get_raw_view_walker().expect("raw view walker");
	let mut cells = Vec::new();
	let mut cell = walker.get_first_child(row).ok();
	while let Some(element) = cell {
		cells.push(element.get_name().expect("cell name"));
		cell = walker.get_next_sibling(&element).ok();
	}
	cells
}

/// Poll the list's row count until it equals `expected`; panics on timeout.
/// The rows sit at depth 2 below the list in the crate's walker.
pub fn wait_for_item_count(list: &UIElement, expected: usize) {
	let deadline = Instant::now() + Duration::from_secs(10);
	loop {
		let count = automation()
			.create_matcher()
			.from(list.clone())
			.depth(2)
			.control_type(ControlType::ListItem)
			.timeout(3_000)
			.find_all()
			.map(|items| items.len())
			.unwrap_or(0);
		if count == expected {
			return;
		}
		assert!(Instant::now() < deadline, "list stayed at {count} rows, expected {expected}");
		std::thread::sleep(Duration::from_millis(500));
	}
}

/// Find a top-level window of `pid` titled `title` (e.g. a modal dialog).
/// Depth 3, not 2: a modal dialog nests under its owner window in the UIA
/// tree, one level deeper than the frame itself.
pub fn find_window(pid: u32, title: &str) -> UIElement {
	let automation = automation();
	let root = automation.get_root_element().expect("desktop root");
	automation
		.create_matcher()
		.from(root)
		.depth(3)
		.filter_fn(Box::new(move |e: &UIElement| Ok(e.get_process_id()? == pid)))
		.control_type(ControlType::Window)
		.name(title)
		.timeout(15_000)
		.find_first()
		.unwrap_or_else(|e| panic!("window \"{title}\" not found: {e}"))
}

/// Find a widget by control type and name inside an arbitrary container
/// element (e.g. a dialog found via `find_window`).
pub fn find_widget_in(container: &UIElement, control_type: ControlType, name: &str) -> UIElement {
	automation()
		.create_matcher()
		.from(container.clone())
		.depth(7)
		.control_type(control_type)
		.name(name)
		.timeout(15_000)
		.find_first()
		.unwrap_or_else(|e| panic!("widget {control_type:?} \"{name}\" not found: {e}"))
}

/// Block until the current tab's embedded WebView exists in the UIA tree
/// (its Chromium child window has appeared); panics on timeout. Closing a
/// tab before creation completes aborts the WebView mid-flight.
pub fn wait_for_webview(pid: u32) {
	let automation = automation();
	let root = automation.get_root_element().expect("desktop root");
	let window = automation
		.create_matcher()
		.from(root)
		.depth(2)
		.filter_fn(Box::new(move |e: &UIElement| Ok(e.get_process_id()? == pid)))
		.control_type(ControlType::Window)
		.timeout(10_000)
		.find_first()
		.expect("app window");
	automation
		.create_matcher()
		.from(window)
		.depth(10)
		.filter_fn(Box::new(|e: &UIElement| Ok(e.get_classname()?.starts_with("Chrome_WidgetWin"))))
		.timeout(30_000)
		.find_first()
		.expect("webview child window");
}

pub fn value(element: &UIElement) -> String {
	let pattern: uiautomation::patterns::UIValuePattern =
		element.get_pattern().expect("ValuePattern");
	pattern.get_value().expect("get value")
}

pub fn click(element: &UIElement) {
	element.click().expect("click");
}

/// Send a key chord OS-wide; the freshly spawned app owns the foreground.
pub fn send_keys(keys: &str) {
	Keyboard::new().send_keys(keys).expect("send keys");
}

/// Wait until the search field has focus and still has it a second later.
pub fn wait_for_search_focus(pid: u32) {
	wait_for_focus(pid, Duration::from_secs(30), is_search_field);
	std::thread::sleep(Duration::from_secs(1));
	wait_for_focus(pid, Duration::from_secs(10), is_search_field);
}

/// Replace the focused field's text by typing ASCII `text` over a
/// select-all; a Hebrew or Greek tab transliterates it. Keystrokes go
/// wherever the foreground focus is, so call `wait_for_search_focus` first.
pub fn type_query(text: &str) {
	assert!(text.is_ascii(), "type_query takes ASCII: {text:?}");
	send_keys("{ctrl}a");
	Keyboard::new().send_text(text).expect("send text");
}

pub fn arrow_down() {
	press(VK_DOWN);
}

pub fn arrow_up() {
	press(VK_UP);
}

pub fn arrow_left() {
	press(VK_LEFT);
}

pub fn delete() {
	press(VK_DELETE);
}

/// Press and release an extended key with its real scan code.
fn press(key: VIRTUAL_KEY) {
	let inputs = [key_input(key, KEYBD_EVENT_FLAGS(0)), key_input(key, KEYEVENTF_KEYUP)];
	let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
	assert_eq!(sent as usize, inputs.len(), "SendInput rejected the key events");
}

fn key_input(key: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
	let scan = unsafe { MapVirtualKeyW(u32::from(key.0), MAPVK_VK_TO_VSC) } as u16;
	let flags = flags | KEYEVENTF_EXTENDEDKEY;
	INPUT {
		r#type: INPUT_KEYBOARD,
		Anonymous: INPUT_0 {
			ki: KEYBDINPUT { wVk: key, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 },
		},
	}
}

type Received = Arc<Mutex<Vec<(String, NotificationProcessing)>>>;

/// Records the UI Automation notification events `pid` raises, from
/// `listen` until drop, through `IUIAutomation5`.
pub struct Notifications {
	automation: IUIAutomation5,
	root: IUIAutomationElement,
	handler: IUIAutomationNotificationEventHandler,
	received: Received,
}

impl Notifications {
	pub fn listen(pid: u32) -> Self {
		unsafe {
			let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
			let automation: IUIAutomation5 =
				CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)
					.expect("IUIAutomation5 unavailable");
			let root = automation.GetRootElement().expect("desktop root");
			// The handler reads the sender's process ID from this cache.
			let cache = automation.CreateCacheRequest().expect("cache request");
			cache.AddProperty(UIA_ProcessIdPropertyId).expect("cache the process ID");
			let received = Received::default();
			let handler: IUIAutomationNotificationEventHandler =
				Collector { pid: pid as i32, received: Arc::clone(&received) }.into();
			automation
				.AddNotificationEventHandler(&root, TreeScope_Subtree, &cache, &handler)
				.expect("register the notification handler");
			Self { automation, root, handler, received }
		}
	}

	/// Poll until a notification reading `text` with `processing` has
	/// arrived; panics on timeout.
	pub fn wait_for(&self, text: &str, processing: NotificationProcessing) {
		let deadline = Instant::now() + Duration::from_secs(10);
		loop {
			let received = self.received.lock().expect("notification log").clone();
			if received.iter().any(|(t, p)| t == text && *p == processing) {
				return;
			}
			assert!(
				Instant::now() < deadline,
				"no notification {text:?} with {processing:?}; received: {received:?}"
			);
			std::thread::sleep(Duration::from_millis(250));
		}
	}
}

impl Drop for Notifications {
	fn drop(&mut self) {
		unsafe {
			let _ = self.automation.RemoveNotificationEventHandler(&self.root, &self.handler);
		}
	}
}

#[implement(IUIAutomationNotificationEventHandler)]
struct Collector {
	pid: i32,
	received: Received,
}

impl IUIAutomationNotificationEventHandler_Impl for Collector_Impl {
	fn HandleNotificationEvent(
		&self,
		sender: Ref<IUIAutomationElement>,
		_kind: NotificationKind,
		processing: NotificationProcessing,
		display: &BSTR,
		_activity: &BSTR,
	) -> windows::core::Result<()> {
		let from_app = sender
			.as_ref()
			.is_some_and(|sender| unsafe { sender.CachedProcessId() }.is_ok_and(|p| p == self.pid));
		if from_app {
			self.received
				.lock()
				.expect("notification log")
				.push((display.display().to_string(), processing));
		}
		Ok(())
	}
}
