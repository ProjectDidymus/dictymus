//! Searching a dictionary with inflected forms.

use dictymus_core::dictionary::DictHandle;
use dictymus_core::forms::Row;
use dictymus_core::normalize::SearchKey;
use dictymus_core::testing;

fn open(write: fn(&std::path::Path) -> std::path::PathBuf) -> (tempfile::TempDir, DictHandle) {
	let dir = tempfile::tempdir().unwrap();
	let dict = DictHandle::open(&write(dir.path()), &testing::test_license_pubkey()).unwrap();
	(dir, dict)
}

/// The rows found for `query`, as (word, lemma) pairs.
fn found(dict: &DictHandle, query: &str) -> Vec<(String, String)> {
	dict.search(&SearchKey::new(query), true)
		.into_iter()
		.map(|row| (dict.row_word(row).to_string(), dict.words()[dict.row_lemma(row)].clone()))
		.collect()
}

fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
	expected.iter().map(|(word, lemma)| (word.to_string(), lemma.to_string())).collect()
}

#[test]
fn a_form_finds_its_lemma_with_and_without_accents() {
	let (_dir, dict) = open(testing::write_greek_forms);
	assert!(dict.has_forms());
	for query in ["λογων", "λόγων", "ΛΟΓΩΝ"] {
		assert_eq!(found(&dict, query), pairs(&[("λόγων", "λόγος")]), "{query}");
	}
}

#[test]
fn a_typed_accent_narrows_the_forms() {
	let (_dir, dict) = open(testing::write_greek_forms);
	assert_eq!(found(&dict, "λογὼν"), pairs(&[]));
	assert_eq!(found(&dict, "ἦν"), pairs(&[("ἦν", "εἰμί"), ("ἦν", "ἠμί")]));
	assert_eq!(
		found(&dict, "ἡν"),
		pairs(&[("ἡνία", "ἡνία"), ("ἡνίκα", "ἡνίκα"), ("ἡνία", "ἡνία"), ("ἡνίαν", "ἡνία")])
	);
}

#[test]
fn forms_match_from_the_first_letter_after_the_lemmas() {
	let (_dir, dict) = open(testing::write_greek_forms);
	assert_eq!(
		found(&dict, "λ"),
		pairs(&[("λόγος", "λόγος"), ("λόγου", "λόγος"), ("λόγων", "λόγος")])
	);
}

#[test]
fn whole_forms_come_before_longer_lemmas() {
	let (_dir, dict) = open(testing::write_greek_forms);
	assert_eq!(
		found(&dict, "ην"),
		pairs(&[
			("ἦν", "εἰμί"),
			("ἦν", "ἠμί"),
			("ἡνία", "ἡνία"),
			("ἡνίκα", "ἡνίκα"),
			("ἡνία", "ἡνία"),
			("ἡνίαν", "ἡνία"),
		])
	);
}

#[test]
fn a_whole_lemma_comes_before_whole_forms() {
	let (_dir, dict) = open(testing::write_greek_forms);
	assert_eq!(
		found(&dict, "ηνια"),
		pairs(&[("ἡνία", "ἡνία"), ("ἡνία", "ἡνία"), ("ἡνίαν", "ἡνία")])
	);
}

#[test]
fn an_empty_query_lists_the_lemmas_only() {
	let (_dir, dict) = open(testing::write_greek_forms);
	let rows = dict.search(&SearchKey::new(""), true);
	assert_eq!(rows, (0..dict.word_count()).map(Row::Lemma).collect::<Vec<_>>());
}

#[test]
fn forms_are_left_out_on_request() {
	let (_dir, dict) = open(testing::write_greek_forms);
	assert!(dict.search(&SearchKey::new("λογων"), false).is_empty());
}

#[test]
fn a_dictionary_without_forms_keeps_its_order() {
	let (_dir, dict) = open(testing::write_hebrew);
	assert!(!dict.has_forms());
	let rows = dict.search(&SearchKey::new("ד"), true);
	assert_eq!(rows.len(), 4);
	assert!(rows.is_sorted_by_key(|&row| dict.row_lemma(row)));
}

#[test]
fn a_form_row_has_the_parsings_from_its_own_lemma() {
	let (_dir, dict) = open(testing::write_greek_forms);
	let parsings: Vec<Vec<String>> = dict
		.search(&SearchKey::new("ἦν"), true)
		.into_iter()
		.map(|row| dict.row_parsings(row))
		.collect();
	assert_eq!(parsings, [["imperf. 3 sing."], ["imperf. 1 sing."]]);
	let whole = dict.search(&SearchKey::new("ηνια"), true);
	assert_eq!(dict.row_parsings(whole[0]), Vec::<String>::new());
	assert_eq!(dict.row_parsings(whole[1]), ["nom. sing.", "voc. sing."]);
}
