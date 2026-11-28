# Braille tables

Vendored verbatim from [liblouis](https://github.com/liblouis/liblouis),
directory `tables/`. Licensed under the GNU LGPL 2.1 or later — see the header
of each file.

## Hebrew (IHBC)

From commit `a3d985689484ace0dfba06249eaee57c46264ba4` (the head of
[liblouis#2068](https://github.com/liblouis/liblouis/pull/2068), which replaces
the positional `$w`-`$z` class references with named classes).

`hbo-ihbc-rules.uti` is the entry table: the 1946 International Hebrew Braille
Code for Classical Hebrew. `hbo-common-rules.uti`, `he-common-consonants.uti`,
`he-common-vowels-ihbc.uti` and `spaces.uti` are its `include` closure. The
upstream top-level table `hbo.utb` additionally pulls in Latin/digit/UEB
character definitions and braille indicators; those are omitted because
Dictymus only feeds pure Hebrew-script runs to the translator.

## Braille ASCII

From commit `05ec44a6ad38a3580675fbbbce56fbabd5d531a1`.

`en-us-brf.dis` is the display table for Braille ASCII (BRF). Dictymus lowercases
its letters.

To update: copy the same files from a newer liblouis checkout and record the
new commit here.
