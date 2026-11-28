# Changelog

All notable changes to this crate are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Every release entry has a `Host storage compatibility` subsection. It is also
copied into the annotated release-tag notes.

## [0.5.0] - 2026-11-27

### Added

- Verb readings. `verb_readings(word)`, as a free function and as an
  `Inflector` method, returns each verb lemma the word can be a form of with
  the forms it can be as that lemma's form: `VerbReading { lemma, forms }`,
  where `forms` is a `VerbForms` set of `VerbForm` values (`Base`, `Present`
  for the non-third-person present, `ThirdPersonSingular`, `Past`,
  `PastParticiple`, `PresentParticiple`). `VerbForm` is `#[non_exhaustive]`.
  `VerbReadings` is a fixed-storage `ExactSizeIterator` like `Lemmas`. The
  candidates and their order are those of `lemmas_for(word, Verb)`, minus any
  with no reading ("took" → take: past; "shown" → show: past participle;
  "cut" → cut: base, present, past, past participle; "saw" → see: past, then
  saw: base, present). Nothing is guessed, `guess_unknown` has no effect, and
  input containing whitespace has no readings. Readings recognise forms; they
  do not generate them.
- Policy tables in `src/policy.rs`: `VERB_PARTS` (635 rows over 386 verbs; what
  a spelling the runtime already reaches is: a WordNet verb form, a regular
  spelling the suffix rules lead back to the lemma such as "showed", or the
  lemma itself) and `VERB_EXTRA_FORMS` (63 rows over 49 verbs; spellings
  neither WordNet nor the suffix rules reach, an Apache-2.0 extension
  layer that leaves the generated tables WordNet-only). The generator checks
  both: sorted and unique, lower-case WordNet verb lemmas, no row redundant
  with the shape rules, no pair in both tables, every `VERB_EXTRA_FORMS` form
  new to WordNet, and every WordNet verb form explained by a row, a shape
  rule or `LEMMA_EXCLUDED`, or generation is refused. `cargo xtask report`
  lists the new rows and any unclassified forms.
- `cargo xtask-inflect --verb-readings`, which prints each word's readings.
- The dev-only `tools/agid-diff/` differential against the Automatically
  Generated Inflection Database (not shipped, not run in CI). Its results
  are in `tools/agid-diff/DIFFERENCES.md`.
- `cargo xtask size` measures a third probe that also links
  `third_person_singular` and `verb_readings`. The README's Cost section is
  re-measured for 0.5.0: +1.16 MB with every function linked, against +1.11 MB
  for lemmatization alone; the noun-only cost is unchanged.

### Changed

- `lemmas_for`, `lemmas` and `lemmatize` as a verb also reach the 63 forms of
  `VERB_EXTRA_FORMS`, after WordNet's own forms. For 61 of them the verb
  lemma candidate list was empty before and `lemmatize` returned the word
  unchanged: "overate" → "overeat", "overeaten" → "overeat", "stricken" →
  "strike", "shorn" → "shear", "resold" → "resell", "babysat" → "babysit",
  "misspoken" → "misspeak", "unwoven" → "unweave". For 2 ("bode", "rebound")
  the new lemma comes after the existing first candidate, so `lemmatize` is
  unchanged ("bode" → "bode", also "bide"; "rebound" → "rebound", also
  "rebind"). With `guess_unknown(true)`, 45 of the 63 spellings (the
  all-letter ones of four or more letters, such as "overate", "stricken",
  "unseen") are no longer unknown verbs, so `third_person_singular` and
  `third_person_singular_phrase` stop guessing for them ("overate" →
  "overates" in 0.4.0, now unchanged). No other lemma, singular, plural or
  third-person output changed.
  Measured by running `cargo xtask-inflect --lemma-candidates` on this tree
  and on 0.4.0 over every form of the table.
- The README, crate docs and `CLAUDE.md` describe verb readings; the README
  now says past tense and past participles are recognised, not generated.

### Host storage compatibility

- Affected seam: lemma candidates (`lemmas_for`, `lemmas`) and
  `lemmatize(.., Verb)` output for the 63 `VERB_EXTRA_FORMS` spellings
  listed in `src/policy.rs`.
- Old and new lexical behaviour: before, these spellings had no verb lemma and
  `lemmatize` returned them unchanged ("overate" → "overate", "stricken" →
  "stricken"); now they give the lemma ("overate" → "overeat", "stricken" →
  "strike"). "bode" and "rebound" gain a second candidate, and their
  `lemmatize` result is unchanged.
- No table, column, serialized codec vocabulary or persisted-identifier shape
  changes. The generated data (`src/data.rs`) and `LICENSE-DATA` are
  unchanged. `singularize`, `pluralize`, `is_noun` and the noun phrase
  functions return what 0.4.0 returned; so do `third_person_singular` and
  `third_person_singular_phrase` with guessing off (the default).
- Opt-in seam: with `guess_unknown(true)`, `third_person_singular` and
  `third_person_singular_phrase` no longer guess a form for 45 of those
  spellings ("overate" → "overates" before, "overate" now), because they are
  now known verb forms. A host that persisted guessed third-person output for
  them will see the input unchanged on a re-run.
- No host migration is required. A host that persisted lemmatized verb output
  for those 61 spellings will see a different canonical lemma if it re-runs
  `lemmatize`.
- The change is host-visible, not bundled-SQLite-only.

## [0.4.0] - 2026-10-23

### Added

- `third_person_singular` and `third_person_singular_phrase`, as free
  functions and as `Inflector` methods. The word function forms the third
  person singular present of a WordNet verb lemma, including capitalised-only
  verbs, with regular suffix rules and listed exceptions ("be" → "is",
  "have" → "has", "gas" → "gasses"). Modals stay unchanged. Unknown verbs
  stay unchanged unless `guess_unknown(true)` is set. The phrase function
  inflects the FIRST whitespace-separated word (verb phrases are head-initial)
  and keeps everything around it byte for byte ("  carry out\n" →
  "  carries out\n"). Finding a verb later in a phrase stays the caller's job.
  Results keep the input's case, including upper-case suffixes for all-caps
  verbs ("LIVE" → "LIVES", "DJ" → "DJS", unlike noun "BOX" → "BOXes"),
  and are `Cow::Borrowed` exactly when unchanged.
- `InflectorBuilder::third_person_singular(verb, form)` and
  `OverrideError::DuplicateThirdPerson`. An override also registers the reverse
  verb lemma unless the verb equals its form (which means unchanged); an
  explicit verb lemma override must agree.
- `MODALS`, `THIRD_PERSON`, `O_ES`, `O_S` and `THIRD_PERSON_EXCLUDED` in
  `src/policy.rs`. The generator checks sorted, unique entries, lower-case
  verb lemmas and WordNet forms where applicable, complete classification of
  consonant + `o` verbs, and classification of WordNet verb forms ending in
  `s` that differ from the generated third person singular. `cargo xtask
  report` lists the new policy rows.
- Round-trip coverage: `lemmatize(third_person_singular(v), Verb) == v`
  holds for every lower-case WordNet verb except 9 spelling variants that
  `lemmatize` canonicalises: ax → axe, poleax → poleaxe, caddy → caddie,
  chevy and chivvy → chivy, programme → program, stymie → stymy,
  swop → swap, whizz → whiz. The 23 capitalised-only verbs that take a
  suffix (Americanize, French, DJ, …) inflect but do not round-trip, because
  no suffix rule of `lemmatize` reaches a capitalised-only lemma. Verbs ending
  in punctuation (nol.pros., o.d., wildin', g.i., o.k.) come back unchanged.

### Changed

- `InflectorBuilder::guess_unknown(true)` also enables a guarded verb guess:
  at least four lower-case ASCII letters, no verb lemma candidates, and no
  ending `s` (except `ss`), `ed` or `ing`. Guessed `-o` words take plain `-s`.
  The noun guess is unchanged; lemmas are never guessed.
- `OverrideError` gains `DuplicateThirdPerson`. The enum is already
  `#[non_exhaustive]`, so matches that compiled against 0.3.0 still compile.
- The README, crate docs and package description cover verb inflection.
  Existing noun, phrase and lemmatization outputs are unchanged.

### Host storage compatibility

None for existing data: `singularize`, `pluralize`, `is_noun`,
`singularize_phrase`, `pluralize_phrase` and lemmatization return what 0.3.0
returned for every input with existing overrides and settings. The new verb
functions and overrides are additive. There are no table, codec or
persisted-identifier shape changes, and no host migration is required.

## [0.3.0] - 2026-10-22

### Added

- Lemmatization. `PartOfSpeech` (`Noun`, `Verb`, `Adjective`, `Adverb`), `Lemma`
  and `Lemmas`, and `lemmas`, `lemmas_for` and `lemmatize`, as free functions
  and as `Inflector` methods. Candidates are WordNet lemmas of the part of
  speech being produced (or overrides), never guesses, in a fixed
  preferred-first order within each part of speech: override, curated choice,
  WordNet forms, suffix rules, the word itself. `lemmas` lists nouns, then
  verbs, adjectives and adverbs, with no preference between parts of speech.
  `lemmatize` keeps the input's case; `Lemma::text` is the lower-case
  dictionary entry. For nouns `lemmatize` equals `singularize`.
- `InflectorBuilder::lemma(form, pos, lemma)` and `OverrideError::DuplicateLemma`.
  A noun lemma override acts as a singular/plural pair.
- Data: `src/verbs.txt`, `src/adjectives.txt`, `src/adverbs.txt` and the
  matching `verb_names.txt`, `adjective_names.txt` and `adverb_names.txt`, with
  `VERB_FORMS`, `ADJECTIVE_FORMS` and `ADVERB_FORMS` in `src/data.rs`.
  `LICENSE-DATA` describes the new derivation.
- `LEMMA_CHOICE` (129 curated rows for forms with more than one reading) and
  `LEMMA_EXCLUDED` in `src/policy.rs`.
- Dev tooling: `cargo xtask report` covers the lemma lists, `cargo xtask-inflect
  --lemma` and `--lemma-candidates`, and `tools/nltk-diff/diff.py --lemma`. The
  NLTK differential agrees on 99.49% of word/part-of-speech pairs over 322k
  words, with every difference bucketed in `tools/nltk-diff/DIFFERENCES.md`.
- `cargo xtask size` measures a lemma probe and reads the package version
  (it was hard-coded to 0.0.0).

### Changed

- The crate docs and README cover lemmatization, and the package description
  mentions it.
- A program that links the lemma functions grows by about 0.50 MB (+1.11 MB total
  against +0.61 MB for nouns only); one that uses only `singularize`,
  `pluralize` and `is_noun` is unchanged. The `.crate` grows from 0.24 to 0.38 MB.
- `singularize`, `pluralize` and `is_noun` output is unchanged (checked
  byte-identical over the full noun list).

### Host storage compatibility

None for existing data: `singularize`, `pluralize` and `is_noun` outputs are
unchanged, so no host migration is required.

New seam, host-visible: `lemmatize` and `lemmas` return new canonical lexical
forms. A host that persists lemmas should treat them as follows.

- The within-part-of-speech candidate order is canonical, because it decides
  what `lemmatize` returns. Future changes to `LEMMA_CHOICE`, the suffix rules or
  the pinned WordNet data change canonical forms and will be recorded here; a
  WordNet bump counts too.
- Candidate text (`Lemma::text`) is lower case, while `lemmatize` keeps the
  input's case pattern.
- A noun `.lemma()` override acts as a singular/plural pair, so it also changes
  `pluralize` for that lemma.

## [0.2.0] - 2026-10-17

### Added

- `singularize_phrase` and `pluralize_phrase`, as free functions and as
  `Inflector` methods. They inflect the last whitespace-separated word of a
  noun phrase with the matching word function (same overrides, case handling
  and `guess_unknown` setting) and keep the rest byte for byte ("Order Lines"
  → "Order Line", "dry dock" → "dry docks"). Head-initial compounds
  ("attorney general") and identifier splitting stay the caller's job.
  ([#2](https://github.com/Trivyn/moult/issues/2))
- `S_REGULAR` in `src/policy.rs`: the closed list of nouns shaped like a
  plural that still take `-es` ("lens", "summons", "yes").

### Changed

- The docs of `singularize`, `pluralize` and `is_noun` say that input
  containing whitespace is returned unchanged (`is_noun`: `false`), and the
  `guess_unknown` docs say that capitalised words are never guessed.

### Fixed

- `pluralize` no longer adds `-es` to a WordNet noun that is already plural.
  A noun that `singularize` keeps, that ends in `s` after a consonant, `e`, a
  digit or an apostrophe, and that has no listed plural, is now left
  unchanged: "thanks", "clothes", "earnings", "geophysics", "1990s" (were
  "thankses", "clotheses", …). Nearly all of these nouns are plural-only.
  418 plural-shaped WordNet lemmas are affected.
  ([#1](https://github.com/Trivyn/moult/issues/1))
- `pluralize` no longer appends a suffix after trailing punctuation: a word
  that ends in a character that is not a letter or digit is unchanged
  ("dock," was "dock,s", "C++" was "C++s"), and so is the last word of
  `pluralize_phrase("dry dock,")`.

### Host storage compatibility

- Change: `pluralize` output changes for the 418 plural-shaped WordNet noun
  lemmas described under Fixed. Nearly all of the 0.1.0 outputs for them were
  non-words ("thankses"); the exception is "triceratops", whose
  "triceratopses" was a valid plural. 0.2.0 returns the input unchanged.
  `cargo xtask report` lists the class ("plural-shaped noun lemmas left
  unchanged by pluralize").
- Change: `pluralize` output changes for a word that ends in a character that
  is not a letter or digit ("dock," to "dock,s" in 0.1.0). Those 0.1.0 outputs
  were non-words; 0.2.0 returns the input unchanged. Host-visible.
- Affected seam: the canonical lexical forms returned by `pluralize` (and
  `Inflector::pluralize`). Host-visible output, not storage-internal.
  `singularize`, `is_noun` and the `guess_unknown` fallback are unchanged.
- Migration: none for hosts that persist singular forms. A host that persisted
  `pluralize` output from 0.1.0 should re-derive plurals for stored words, or
  map the old `-eses`/`-ses` non-words back to their input.
- The new phrase functions add no new canonical forms: a phrase's result is
  its last word's word-function result, with the rest unchanged.

## [0.1.0] - 2026-10-17

### Added

- `singularize` and `pluralize`, returning `Cow<'_, str>`, borrowed when the
  word comes back unchanged.
- `is_noun`, which tells a word Open English WordNet knows as a noun from one
  it does not.
- `Inflector` and `InflectorBuilder`, for caller-supplied pairs and invariant
  words, with `OverrideError` for duplicate or conflicting pairs.
- `InflectorBuilder::guess_unknown(bool)`, an opt-in. By default a word that no
  dictionary-checked step resolves comes back unchanged from `singularize`;
  with the option on, a guarded fallback (known-head check, refusal endings)
  reduces regular plurals of words WordNet lacks ("microservices"). It is
  best-effort and can produce a non-word for a compound ("afterhours"). The
  acronym-plural rule, `pluralize` and `is_noun` do not depend on it.
- A dev-only generator (`cargo xtask gen-data`) that writes the word tables
  committed in `src/data.rs`, byte-identical for the pinned Open English
  WordNet 2025 release.
- Curated policy lists in `src/policy.rs`: invariant nouns, irregular forms,
  curated singular and plural choices, excluded forms, man-regular nouns and ch-regular nouns.
- `src/others.txt`: words ending in `s` that WordNet lists only under parts of
  speech other than noun (verbs, adjectives, adverbs). The opt-in unknown-word guess leaves them unchanged
  ("perhaps", "sometimes", "besides").

### Host storage compatibility

- Change: first release with defined outputs. 0.0.0 panicked on every call, so
  no host can have persisted moult output from it. No migration is required.
- Affected seam: the canonical lexical forms returned by `singularize` and
  `pluralize`. This is host-visible output, not storage-internal.
- Canonical forms of the default path (no `guess_unknown`) are what hosts
  should persist. Enabling `guess_unknown(true)` changes the canonical form of
  words outside WordNet ("microservices" becomes "microservice"), so a host
  must not switch the option on or off for stored data without a migration.
- Hosts that persist forms derived from moult should treat any future change
  to the pinned WordNet release, to `src/policy.rs`, or to the resolution rules
  as a change in canonical lexical forms. Later entries will record such
  changes here, with whether a host migration is needed.
