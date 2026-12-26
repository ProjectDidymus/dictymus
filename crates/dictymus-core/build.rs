//! Writes the braille tables Dictymus uses from louis-tables to `OUT_DIR`,
//! each as one file without includes.

use std::{env, fs, path::Path};

const TABLES: [&str; 2] = ["hbo-ihbc-rules.uti", "en-us-brf.dis"];

fn main() {
	println!("cargo::rerun-if-changed=build.rs");
	let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
	for name in TABLES {
		fs::write(Path::new(&out).join(name), flatten(name))
			.unwrap_or_else(|e| panic!("couldn't write {name}: {e}"));
	}
}

/// The table called `name`, with the flattened content of each table it
/// includes in place of the `include` line.
fn flatten(name: &str) -> String {
	let table = louis_tables::get(name).unwrap_or_else(|| panic!("louis-tables has no {name}"));
	let mut out = String::new();
	for line in table.lines() {
		if let Some(included) = line.strip_prefix("include ") {
			out.push_str(&flatten(included.trim()));
		} else {
			out.push_str(line);
			out.push('\n');
		}
	}
	out
}
