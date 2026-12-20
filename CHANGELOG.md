# Changelog

All notable changes to this crate are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Every release entry has a `Host storage compatibility` subsection. It is also
copied into the annotated release-tag notes.

## [0.8.0] - 2026-12-19

### Added

- Related senses, under the existing `senses` feature. `Sense::related()`
  gives the senses one WordNet relation away from a sense, as an iterator of
  `RelatedSense { relation, sense }`. `Relation` has four kinds: `Similar`,
  `Hypernym` (broader), `Hyponym` (narrower) and `AlsoSee`. From the noun
  "customer" (members "customer", "client") the related senses reach
  "consumer" by hypernym and "buyer", "purchaser", "patron" and "shopper" by
  hyponym. Each related sense is an ordinary `Sense`: `members()`,
  `part_of_speech()`, `id()` and `gloss()` work as before, and `sense(id)`
  resolves its id to the same value.
- The order is fixed and documented: similar, then hypernym, hyponym and
  also-see, and within a kind the order WordNet lists them in. It is not a
  ranking; the crate does not score or choose. One step only: `related()` on a
  related sense takes the next. Hypernym and hyponym mirror each other and
  similar and also-see hold both ways, and the generator refuses a release
  where they do not. No sense comes twice under one relation. A sense can
  come under two: WordNet has 27 pairs of verb senses that are similar and
  are also hypernym and hyponym of each other ("breathe" and one sense of
  "respire").
- All four parts of speech are covered: hypernyms and hyponyms for nouns and
  verbs, similar senses for adjectives and verbs, also-see mostly for
  adjectives. 99,047 of the 107,535 synsets have at least one related sense,
  202,326 links in all (hypernym and hyponym 88,106 each, similar 23,146,
  also-see 2,968).
- Open English WordNet 2026 has no instance hypernym or instance hyponym
  relation: a named thing has its class as a plain hypernym ("Department of
  State": "executive department"), so there is no kind for instances.
  `Relation` is
  `#[non_exhaustive]`, and the generator stops on a relation type it does not
  know, so a later edition that marks instances gets a kind of its own instead
  of being dropped.
- A fourth generated sense table, `src/sense_relations.txt` (synset id to the
  ids of its related synsets, each with the symbol of its relation), derived
  by `cargo xtask gen-data` from the pinned release. `LICENSE-DATA` describes
  the derivation. The other tables are byte-identical to 0.7.0.
- The crate docs now state the order of `senses` and `senses_for` within a
  part of speech in full. It is Open English WordNet's sense order for the
  lemma: the order of the senses under the lemma's entry in the release, which
  carries no other sense number. Two cases join more than one entry: a
  spelling in two cases ("state", "State"; the lower-case spelling's senses
  first) and the 53 lemmas with two entries in one part of speech (the noun
  "bass"; the entries in the order of the release). The behaviour is that of
  0.7.0; only the documentation and a test are new.
- Cost: with the feature off, the API, binary size and compile time are
  unchanged. The new table ships in the package either way, so the `.crate`
  grows from 5.66 MB to 6.64 MB (66.4% of the crates.io limit) and `src/` from
  15.67 MB to 19.20 MB. With the feature on, the relations table is linked
  only by `related()`: a stripped release binary that calls it is 3.55 MB
  larger, and one that calls `senses` but not `related()` is the size it was
  in 0.7.0 (+7.48 MB over the program without moult). `cargo xtask size`
  measures both and fails if the table is linked without the call. A call
  allocates nothing: about 0.72 µs for `related()` and about 0.36 µs for each
  related sense read (Apple M5 Pro, averaged over every synset).
- Out of scope: words derived from one another ("supplier", "supply").
  WordNet states derivation between the words of senses, not between senses,
  so it needs a table and a call of its own: 73,518 links over 49,546 word
  senses, about 2.45 MB of source and 0.85 MB of package. It is left out until
  there is a measured need. Also out: antonyms, WordNet's other synset
  relations (part and whole, topic, cause), walks of more than one step, and
  any ranking or similarity score.

### Host storage compatibility

None. The pinned edition stays Open English WordNet 2026: no synset id is
removed (0), no synset's members or gloss change (0), and no existing function
changes its output. The crate has no storage of its own.

For hosts that start to store what the new call returns: the order of
`Sense::related()` and the names of the `Relation` kinds are documented shape.
A later change to either, or an edition that adds or removes relations, will
be recorded in this subsection. No host migration is required.

## [0.7.0] - 2026-12-18

### Added

- A word-sense and synonym lookup behind the new cargo feature `senses`, off
  by default. `senses(lemma)` lists the senses of a lemma across all parts of
  speech, `senses_for(lemma, pos)` those of one part of speech, and
  `sense(id)` resolves a stored `SynsetId`. A `Sense` is a WordNet synset:
  `id()`, `part_of_speech()`, `gloss()` (WordNet's definition) and `members()`
  (its lemmas: the looked-up lemma and its synonyms). `SynsetId` is `Copy`,
  displays and parses as `oewn-07183274-n`, and `WORDNET_EDITION` names the
  pinned edition ("2026").
- The input is a lemma as WordNet writes it, matched whole and
  case-insensitively, and may contain spaces ("purchase order"). It is never
  split, trimmed, inflected or lemmatized; input that is not a WordNet lemma
  gives no senses, and nothing is guessed. Callers with inflected input
  compose with `lemmas_for` or `singularize_phrase`. Senses come back noun,
  verb, adjective (satellites included), then adverb, and within a part of
  speech in WordNet's own order, which is not a frequency ranking. Members and
  glosses are returned as WordNet writes them, multiword members included.
  The functions are free functions, so `Inflector` overrides do not apply, and
  lookups do not allocate except for non-ASCII input or input over 64 bytes.
- Three generated tables carry the data: `src/sense_index.txt` (lower-cased
  lemma to synset ids), `src/synsets.txt` (synset id to members) and
  `src/glosses.txt` (synset id to gloss). They are derived by `cargo xtask
  gen-data` from the pinned release, and `LICENSE-DATA` describes the
  derivation. The feature itself changes no word table and no inflection
  function; the changes to those in this release are listed below.
- Cost: with the feature off, the API, binary size and compile time are
  unchanged. The tables ship in the package either way, so the `.crate` grows
  from 0.43 MB to 5.66 MB. With the feature on, a program pays 6.87 MB of
  binary for the index and member tables once it calls the lookup, and
  7.65 MB more once it calls `gloss()`.
- Out of scope: relations such as hypernyms, ranking or choosing a sense,
  similarity scores and usage examples.

### Changed

- The pinned WordNet release moves from Open English WordNet 2025 to 2026
  (`data/MANIFEST.toml`; the generated tables are regenerated). 25 words are
  added and 2 are removed; the form tables are unchanged. Added nouns:
  "audiobook", "beanpole", "boba", "carnivoran", "chatbot", "chatterbot",
  "e-book", "ebook", "reanimation", "rizz"; name "ASR"; verbs "mog", "pish",
  "pooh", "pshaw", "reacquaint", "rizz"; adjectives "bendy", "derpy", "fun",
  "hangry", "rebel", "woke"; adverbs "derpily", "thereunder". Removed: noun
  "troponomy" and adverb "derp". Table sizes are now 44552 nouns, 4115 names,
  8734 verbs, 20324 adjectives and 3774 adverbs.

### Fixed

- Verbs WordNet knows whose past needs a doubled final consonant, but whose
  doubled form WordNet does not list, had a non-word past from the regular
  rule. They are now in `PAST_DOUBLE`: "mog" ("moged" → "mogged"), "air-drop"
  ("air-droped" → "air-dropped"), "co-occur" ("co-occured" → "co-occurred"),
  "cross-refer" ("cross-refered" → "cross-referred"), "screenshot"
  ("screenshoted" → "screenshotted"), "chit-chat", "air-ship", "bed-hop",
  "comparison-shop", "dry-rot", "flat-hat", "flim-flam", "gift-wrap",
  "globe-trot", "hop-skip", "hot-dog", "one-step", "she-bop", "side-slip" and
  "two-step".
- The irregular compounds "by-bid" and "render-set" now keep the unchanged
  past of "bid" and "set" ("by-bided" → "by-bid", "render-seted" →
  "render-set").
- Other compounds of an irregular or doubling verb, which WordNet lists
  without forms, took a regular past. They now follow their last element:
  "chicken-fight" and "chickenfight" ("chicken-fighted" → "chicken-fought"),
  "fistfight" ("fistfought"), "prizefight" ("prizefought"), "film-make"
  ("film-made"), "sharpshoot" ("sharpshot"), "finedraw" (past "finedrew",
  participle "finedrawn"), "dispread" (unchanged, as "spread") and "re-equip"
  ("re-equiped" → "re-equipped"). The new forms lemmatize back to their verbs,
  and `verb_readings` no longer reads the old regular spellings
  ("fistfighted", "dispreaded") as their past.
- The three hyphenated verbs that end in a particle inflected the particle.
  They now inflect their first element and keep the hyphen, as their spaced
  spellings do in a phrase ("log in" → "logs in", "logged in"): "log-in"
  ("log-ins" → "logs-in", "log-ined" → "logged-in"), "matt-up" ("matts-up",
  "matted-up") and "white-out" ("whites-out", "whited-out"). The new forms
  are rows of `VERB_EXTRA_FORMS`; `THIRD_PERSON` may now name such a row
  where WordNet has no form. The closed spelling "whiteout" keeps
  "whiteouts" and "whiteouted".

### Host storage compatibility

- Affected seam: the output of `singularize`, `lemmatize`, `lemmas`,
  `lemmas_for`, `is_noun`, `third_person_singular`, `past_tense`,
  `past_participle`, `past_tense_forms`, `past_participle_forms` and
  `verb_readings`, of their `_phrase` variants (`singularize_phrase`,
  `third_person_singular_phrase`, `past_tense_phrase`,
  `past_participle_phrase`) and of the `Inflector` methods of the same names,
  for the added and removed words and the fixed verbs above. The crate has no
  storage of its own, so the change is host-visible.
- Old and new behaviour: `singularize("chatbots")` was "chatbots", now
  "chatbot"; `singularize("troponomies")` was "troponomy", now unchanged;
  `past_tense("reacquaint")` was "reacquaint", now "reacquainted";
  `past_tense("air-drop")` was "air-droped", now "air-dropped";
  `past_tense("fistfight")` was "fistfighted", now "fistfought";
  `past_tense_phrase("re-equip the team")` was "re-equiped the team", now
  "re-equipped the team"; `third_person_singular("log-in")` was "log-ins",
  now "logs-in"; `past_tense("log-in")` was "log-ined", now "logged-in";
  `verb_readings("log-ins")` named "log-in" and is now empty;
  `past_tense("mog")` was "mog" (unknown verb), now "mogged".
- A host that stored a value derived from one of these inputs must re-derive
  it. A host migration is required only for hosts that persisted outputs for
  the words listed above; for all other inputs the outputs are unchanged.
- The `senses` feature changes the output of no existing function. It
  introduces a new derived persistent identifier, the synset id (`SynsetId`,
  written `oewn-NNNNNNNN-p`), valid for the pinned WordNet edition named by
  `WORDNET_EDITION`. A host that stores ids should store the edition with
  them and handle `sense(id)` returning `None`. Future WordNet bumps will list
  the removed ids here. No host migration is required to adopt 0.7.0 for the
  feature itself. The packaged crate grows to 5.66 MB whether or not the
  feature is enabled.
- Synset ids across the pin change (2025 → 2026): the edition has 107,535
  synsets against 107,519. 55 ids are new and 39 are gone. Of the ids in both
  editions, 62 have different members and 37 a different gloss, 89 synsets in
  all. No earlier release exposed synset ids, so no host holds a removed one;
  from this release on a removed id is a host-visible change. The 39 ids the
  2026 edition no longer has: `oewn-00018727-r`, `oewn-00208155-n`,
  `oewn-00223145-s`, `oewn-00711454-v`, `oewn-00905166-v`, `oewn-01078146-s`,
  `oewn-01208990-s`, `oewn-01757404-v`, `oewn-01852317-n`, `oewn-02132531-v`,
  `oewn-02297229-n`, `oewn-02300094-n`, `oewn-02300590-n`, `oewn-02300870-n`,
  `oewn-02301809-n`, `oewn-02302157-n`, `oewn-02306429-n`, `oewn-02310333-n`,
  `oewn-02311387-n`, `oewn-02313237-n`, `oewn-02352097-s`, `oewn-02479168-s`,
  `oewn-05698967-n`, `oewn-06427692-n`, `oewn-07001985-n`, `oewn-08481460-n`,
  `oewn-08662608-n`, `oewn-13800883-n`, `oewn-14509706-n`, `oewn-80258799-n`,
  `oewn-81484980-r`, `oewn-81779340-n`, `oewn-83131879-n`, `oewn-84172907-n`,
  `oewn-86432478-n`, `oewn-86613990-n`, `oewn-89071275-n`, `oewn-89665091-n`,
  `oewn-90010601-s`.

## [0.6.0] - 2026-12-02

### Added

- Past tense and past participle generation. `past_tense(verb)` and
  `past_participle(verb)` form the two past slots of a verb, as free functions
  and `Inflector` methods ("take" → "took", "taken"; "mentor" → "mentored";
  "be" → "was", "been"; "can" unchanged). `past_tense_phrase` and
  `past_participle_phrase` inflect the FIRST whitespace-separated word and keep
  the rest byte for byte, like `third_person_singular_phrase`.
  `past_tense_forms` and `past_participle_forms` return the new
  `InflectedForms<'_>`: a fixed-capacity `ExactSizeIterator` of `Cow` strings,
  the canonical form first, each keeping the input's case, empty for input that
  is empty or contains whitespace ("cancel" → "canceled", "cancelled"; at most
  three forms per slot, "chide"). Every item of a lower-case WordNet verb reads
  back through `verb_readings` as that slot of the verb, except the unchanged
  input of a modal, "beware" or a verb ending in punctuation ("o.d."); guessed
  forms of unknown words and forms of capitalised-only verbs do not read back.
- Resolution per slot, with the order documented in the crate docs: override;
  not a word; modals and "beware"; a `PAST_CHOICE` row, else the lemma's single
  `VERB_PARTS` / `VERB_EXTRA_FORMS` row; a known WordNet verb takes the regular
  rule (`-d`, `-ied`, `-ed`) with the final consonant doubled when `PAST_DOUBLE`
  lists it, or when WordNet lists the doubled form and the verb does not end in
  `l` and is not in `PAST_SINGLE`; an unknown verb is unchanged unless
  `guess_unknown(true)`, which applies the third person guess gate, never
  doubles, and refuses a word whose doubling it cannot know. The spelling is
  American ("canceled", "traveled"); `verb_readings` and lemmatization still
  accept the British ones ("travelled", "cancelled"). All-caps verbs take an
  upper-case suffix ("LIVE" → "LIVED").
- Overrides: `InflectorBuilder::past_tense(verb, form)` and
  `past_participle(verb, form)`, and `OverrideError::DuplicatePastTense` and
  `DuplicatePastParticiple`. An override form given as input is unchanged, and
  gives the form its `Past` or `PastParticiple` reading in `verb_readings`.
- Policy tables in `src/policy.rs`: `PAST_CHOICE` (144 rows), `PAST_DOUBLE`
  (96), `PAST_SINGLE` (9), `PAST_DEFECTIVE` (1) and `PAST_VARIANTS` (7), all
  validated by `cargo xtask gen-data` and `cargo xtask report`. They are
  hand-written Apache-2.0 policy; the generated tables are unchanged.
- `cargo xtask-inflect --past`, which prints each word's past tense, past
  participle and both forms lists. `tools/agid-diff/diff.py --check` now also
  compares moult's generated past forms with AGID (`expected-past.tsv`): of 418
  rows, 358 are missing from AGID, 21 differ by choice, 14 differ for another
  reason (each with a per-row reason in `DIFFERENCES.md`) and 25 forms are not
  attested.
- `cargo xtask size` measures a fourth probe that also links `past_tense`,
  `past_participle` and their `_forms`. The README's Cost section is
  re-measured for 0.6.0 (macOS arm64, rustc 1.98.1): +1.16 MB with every
  function linked, against +1.14 MB with the verb functions before it and +1.11
  MB for lemmatization alone; the noun-only cost (+0.61 MB) is unchanged.
  `.crate` 424 KB.

Measured: over the 8,722 lower-case WordNet verbs that are not modals,
"beware" or punctuation-ending, every past tense, past participle and
`_forms` item reads back through `verb_readings` as its slot; 543 lemmas agree
with WordNet's doubled rows; the most forms in one slot is 3 ("chide").

### Changed

- `verb_readings` and `lemmas_for(.., Verb)` (so `lemmatize` and `lemmas`) reach
  four more spellings from new `VERB_EXTRA_FORMS` rows: "undergrew" reads as a
  past of "undergrow", and "anticked", "tarmacked" and "zincked" read as a past
  and past participle of "antic", "tarmac" and "zinc". Before, no verb lemma
  candidate existed for them and `lemmatize` returned them unchanged. With
  `guess_unknown(true)`, `third_person_singular("undergrew")` no longer guesses
  "undergrews", because "undergrew" is now a known verb form; the other three
  end in `ed` and were never guessed. No other lemma, singular, plural,
  third-person or reading output changed.
- A past tense or past participle override adds the matching reading for its
  form to `verb_readings` of an `Inflector`.
- The README, crate docs and `CLAUDE.md` describe the past functions, and no
  longer say past forms are only recognised.

### Host storage compatibility

- Affected seam: `verb_readings`, `lemmas_for(.., Verb)`, `lemmas` and
  `lemmatize(.., Verb)` for four spellings added to `VERB_EXTRA_FORMS`
  ("undergrew", "anticked", "tarmacked", "zincked"), and `verb_readings` of an
  `Inflector` with past tense or past participle overrides.
- Old and new lexical behaviour: before, the four spellings had no verb lemma
  and no reading, and `lemmatize` returned them unchanged ("undergrew" →
  "undergrew", "zincked" → "zincked"); now they give "undergrow" (past),
  "antic", "tarmac" and "zinc" (past and past participle). An `Inflector`
  override form is now a reading of its verb in the overridden slot. Every
  other word returns what 0.5.0 returned, and the new generation functions add
  output without changing existing functions. With `guess_unknown(true)`,
  `third_person_singular("undergrew")` is now unchanged instead of
  "undergrews".
- No table, column, serialized codec vocabulary, canonical lexical form of an
  existing word or persisted-identifier shape changes. The generated data
  (`src/data.rs`, `src/*.txt`) is unchanged, and so is `LICENSE-DATA`: no new
  source data enters the crate (the policy lists are hand-written, and the AGID
  database used by the dev-only differential is not shipped).
- No host migration is required. A host that persisted verb readings or lemma
  candidates for those four spellings, or that stored `lemmatize` output for
  them, will see new readings and a different canonical lemma if it re-derives;
  a host that persisted the guessed "undergrews" will see the input unchanged
  on a re-run. Past forms a host stores from the new functions are new data.
- The change is host-visible, not bundled-SQLite-only.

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
