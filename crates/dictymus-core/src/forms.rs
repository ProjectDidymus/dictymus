use crate::normalize::SearchKey;
use opendict::Dictionary;

/// A row of a result list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
	/// A lemma, by its word index.
	Lemma(usize),
	/// An inflected form, by its index in the dictionary's synonym list.
	Form(usize),
}

/// The inflected forms of a dictionary, sorted by their base letters.
#[derive(Default)]
pub(crate) struct FormIndex {
	/// The base letters of every form, back to back in synonym order.
	letters: String,
	/// Where the letters of each form end.
	ends: Vec<u32>,
	/// Synonym indices, sorted by the letters of the form.
	order: Vec<u32>,
}

impl FormIndex {
	/// Index the synonyms of `dict`, leaving out those of a missing word.
	pub fn new(dict: &dyn Dictionary) -> Self {
		let mut index = Self::default();
		let words = dict.word_count();
		for i in 0..dict.synonym_count() {
			if let Some((form, word)) = dict.synonym(i)
				&& word < words
			{
				SearchKey::push_letters(form, &mut index.letters);
				index.order.push(i as u32);
			}
			index.ends.push(index.letters.len() as u32);
		}
		let mut order = std::mem::take(&mut index.order);
		order.sort_unstable_by_key(|&i| (index.letters_of(i), i));
		index.order = order;
		index
	}

	pub fn is_empty(&self) -> bool {
		self.order.is_empty()
	}

	/// The forms with exactly these letters, and the longer ones that start
	/// with them.
	pub fn starting_with(&self, letters: &str) -> (&[u32], &[u32]) {
		let from = self.order.partition_point(|&i| self.letters_of(i) < letters);
		let found = &self.order[from..];
		let found = &found[..found.partition_point(|&i| self.letters_of(i).starts_with(letters))];
		found.split_at(found.partition_point(|&i| self.letters_of(i).len() == letters.len()))
	}

	fn letters_of(&self, synonym: u32) -> &str {
		let i = synonym as usize;
		let start = if i == 0 { 0 } else { self.ends[i - 1] as usize };
		&self.letters[start..self.ends[i] as usize]
	}
}

/// The parsings of `form` in the `data-forms` elements of an article.
pub(crate) fn parsings(article: &str, form: &str) -> Vec<String> {
	let mut found = Vec::new();
	for rest in article.split("<div data-forms=\"").skip(1) {
		let forms = unescape(rest.split('"').next().unwrap_or_default());
		for line in forms.lines() {
			let mut fields = line.split('\t');
			if fields.next() == Some(form) {
				found.extend(fields.map(str::to_string));
			}
		}
	}
	found
}

fn unescape(value: &str) -> String {
	value
		.replace("&lt;", "<")
		.replace("&gt;", ">")
		.replace("&quot;", "\"")
		.replace("&#x27;", "'")
		.replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
	use super::parsings;

	#[test]
	fn parsings_are_unescaped() {
		let article = "<p>x</p><div data-forms=\"a\t&quot;b&quot; &amp;lt; c&#x27;s\td\"></div>";
		assert_eq!(parsings(article, "a"), ["\"b\" &lt; c's", "d"]);
	}

	#[test]
	fn only_the_form_itself_is_read() {
		let article = "<div data-forms=\"ab\tlonger\na\tshort\"></div>";
		assert_eq!(parsings(article, "a"), ["short"]);
		assert!(parsings(article, "b").is_empty());
		assert!(parsings("<p>a</p>", "a").is_empty());
	}
}
