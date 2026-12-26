# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.6.0] - 2026-12-26

### Added

- Search by inflected form, in dictionaries that list them: λόγων finds λόγος.
  The list shows each form with its lemma and its parsing.
  To list lemmas only, turn off "Show inflected forms in the list" in File → Options

### Changed

- Errors while checking for or installing an update are shown in the language of the interface.
  Before, their details were in English
- On Windows, Left and Right in the search field stop at every Hebrew vowel point and dagesh.
  Your screen reader reads each one by itself, and you can replace one without retyping the word.
  Before, the arrow keys skipped them along with their letter
- In the braille view, capitals in the search field count as small letters
- Hebrew braille follows the current liblouis tables

### Fixed

- On Windows, Dictymus comes back in front of other windows after installing an update.
  Before, it reopened behind whatever you were doing

## [0.5.0] - 2026-10-22

### Added

- A user guide in English and Dutch.
  Help → View Help in Browser (F1) opens it in your web browser, in the language of the interface.
  It explains how to search, lists the keys of the Logos layout for Hebrew and Greek, and covers the braille view,
  protected dictionaries, the options and updates

### Fixed

- In Hebrew and Greek dictionaries, Alt with a letter now opens its menu, such as Alt+H for Help.
  Before, the search field typed the letter's Hebrew or Greek counterpart instead
- The last entries of a dictionary, such as תֹּתַר in the Hebrew dictionary, show their article again.
  Since 0.4.0 they showed "Article unavailable."
- Installing an update keeps the dictionaries you had open.
  Before, Dictymus restarted with the dictionaries that were open when you last closed it

## [0.4.1] - 2026-10-17

### Changed

- On Windows, the file properties of `dictymus.exe` show Dictymus, Project
  Didymus and the copyright notice
- The update channel defaults to stable for every build, and Options no
  longer offers "Default for this build"; development builds follow the
  development channel only when it is chosen in Options

### Fixed

- Automatic updates on macOS find the new disk image again

## [0.4.0] - 2026-09-24

### Added

- The search field keeps a history of the entries you visited in its tab:
  press Down in the field to go back to an earlier entry and Up to come
  forward again, or open its list to pick one. An entry is recorded when you
  press Enter in the search field, activate it in the list, or leave it by
  following a cross-reference. The history is cleared when the tab closes
- In Hebrew dictionaries, typing `"` in the search field enters ע, as an
  alternative to `` ` ``
- The search field now takes the whole Logos Biblical Hebrew keyboard: `a e i
  o u` enter the short vowels (`o` is a qamats), `,` a sheva and `.` a dagesh,
  Shift+letter the final forms, long vowels (Shift+o is the holam) and hataf
  vowels, `[` and `]` shin with its sin or shin dot, and Shift+u a shureq
- In Greek dictionaries, Shift enters capitals, `v` the final sigma, and the
  accent and breathing keys of the Logos Biblical Greek keyboard enter their
  marks
- Hebrew can be shown as ASCII braille: turn on Options → Braille → Show
  Hebrew as ASCII braille, and the lemma list and articles show Hebrew in
  International Hebrew Braille Code as lowercase Braille ASCII, while the
  search field takes an ASCII braille query. Text in other scripts stays as
  it is
- The About dialog names the braille components licensed under the LGPL
  (louis-rs and the liblouis Hebrew tables) and where their source code is
  available

### Changed

- Points and accents you type now narrow the search: `dber` finds only דֶּבֶר
  and דֹּבֶר, while `dbr` still finds every pointing of דבר. A point you do
  not type matches any pointing, and cantillation, meteg and rafe never count
- The ASCII braille search follows the same rule: a vowel cell or a dagesh
  letter form narrows the list, a plain consonant cell matches any pointing
- Screen reader messages, such as the number of search results or the name
  of a closed tab, are now sent as notifications rather than read from the
  status bar, which still shows them. On Windows a message waits for the
  speech in progress; on macOS VoiceOver now speaks them too

## [0.3.0] - 2026-08-15

### Added

- Dictionaries can now come as a single `.dicty` file instead of a folder
  of separate files
- Protected dictionaries, which open only with the personal `.dictykey`
  license file you receive from the publisher
- A Licenses window (File → Licenses, Ctrl+L) listing the licenses you have
  installed, with buttons to import a new one or remove one you no longer
  need
- Opening a protected dictionary without its license now offers to import
  the license there and then; a license file kept next to the dictionary is
  also found automatically
- A command-line tool for publishers, to package dictionaries and issue
  licenses for them
- The Windows installer can offer to open `.dicty` files with Dictymus when
  you double-click them
- macOS now gets a real Dictymus application on a disk image you drag to
  your Applications folder, instead of a bare program file (Apple silicon,
  macOS 11 or later)
- macOS now checks for new versions at startup and through Help → Check for
  Updates; the download is verified, but you install it yourself

## [0.2.0] - 2026-08-15

### Added

- The user interface is now available in Dutch alongside English, following
  the Windows display language by default
- An Options dialog (File menu) with the interface language, whether to
  check for updates on startup, and the update channel
- The Windows installer can now also run in Dutch

### Fixed

- Opening a dictionary now places keyboard focus in the search field instead
  of the tab bar

## [0.1.0] - 2026-08-14

### Added

- Native, fully accessible desktop UI (wxWidgets via wxDragon) with
  first-class screen reader support
- StarDict and MDict dictionary reading through opendict-rs, including
  random-access `.dict.dz` without a side-by-side `.dict` file
- Tabbed interface for working with multiple dictionaries at once
- Live, incremental lemma search with on-the-fly Biblical keyboard
  transliteration for Hebrew and Greek, based on Logos keyboard layout
- Diacritic-insensitive matching: unpointed Hebrew and unaccented Greek
  queries match pointed and accented lemmas
- Automatic per-dictionary language detection (Hebrew or Greek)
- Articles rendered in an embedded WebView with `bword://` cross-reference
  links
- Bundled SBL BibLit font covering Hebrew, Greek, and Latin in a single face
- Open dictionaries remembered between sessions
- Automatic updates on Windows (stable and dev channels) with
  minisign-verified downloads
- Installer welcome page and a license agreement page covering the MIT
  License and the SBL BibLit font license
