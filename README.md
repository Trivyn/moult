# moult

**English noun inflection, verb third-person-singular, past tense and past participle forms, lemmatization and verb readings checked against a dictionary.**

```rust
assert_eq!(moult::singularize("waves"), "wave");
assert_eq!(moult::singularize("analysis"), "analysis");
assert_eq!(moult::pluralize("criterion"), "criteria");
assert_eq!(moult::third_person_singular("live"), "lives");
assert_eq!(moult::past_tense("take"), "took");
assert_eq!(moult::past_participle("take"), "taken");
assert_eq!(moult::lemmatize("made", moult::PartOfSpeech::Verb), "make");
assert_eq!(moult::verb_readings("shown").first().unwrap().lemma, "show");
```

Suffix rules alone get English plurals wrong in both directions. Some
over-fire ("waves" → "wafe", "police" → "polouse", "quota" → "quotum");
others under-fire ("analysis" → "analysi", "gas" → "ga"). `moult` keeps the
rules, but when singularizing accepts a rule's output only when it is a noun
that [Open English WordNet](https://en-word.net/) knows (plural rules form a
plural from the word itself, as a plural is not a lemma). Irregular forms
("mice", "criteria") come from WordNet's own form list. A word WordNet does not
contain comes back unchanged from `singularize`, unless you opt in to a
conservative guess (see [Unknown words](#unknown-words)).

All of them return a `Cow<'_, str>`, borrowed when the word comes back
unchanged, so the common case allocates nothing.

An optional feature, `senses`, adds a WordNet word-sense and synonym lookup:
the senses of a lemma, each with a stable id, a gloss, its member lemmas and
the senses WordNet relates it to (see [Senses](#senses)).

## How it decides

The resolution order is documented in the crate docs on
[docs.rs](https://docs.rs/moult) (`src/lib.rs`). For nouns, in short:

- Caller overrides come first. Nothing else can change their answer.
- Invariant nouns ("data", "news", "series") are unchanged.
- Irregular forms come from WordNet's form list, with curated choices for
  words that have more than one reading ("leaves" → "leaf").
- A word WordNet lists only under parts of speech other than noun (verbs,
  adjectives, adverbs; "alas" is filed as an adverb) is unchanged, unless a
  checked rule reduces it to a noun whose own plural is exactly that word
  ("bats" → "bat"; "alas" stays).
- Singular suffix rules apply only when their output is a WordNet noun.
- A word WordNet knows as singular is unchanged.
- A word no step above resolves is unchanged ("microservices" stays), unless
  the `Inflector` opts in with `guess_unknown(true)`.

Verbs follow the same rule: a lemma candidate is always a WordNet verb (or an
override), and a verb reading is a candidate plus the forms a hand-written,
generator-checked policy table gives the spelling, or the regular suffix shape.
A past tense or past participle is formed only for a WordNet verb (or an
override), from the policy tables or the regular rule, unless the `Inflector`
opts in with `guess_unknown(true)`.
Verb spellings that neither WordNet nor the suffix rules reach ("overate",
"stricken") come from a small
policy extension table, `VERB_EXTRA_FORMS`, in `src/policy.rs`. It is
Apache-2.0 code like the other policy lists; the generated tables stay
WordNet-only.

Every answer is deterministic and, for singulars, checked against the dictionary;
guessing happens only if you opt in. The crate has no dependencies, is
`no_std` (with `alloc`), and compiles its word tables in, so there are no
runtime files and no WordNet install.

## Case

Lookup is case-insensitive, and output keeps the input's case pattern:

```rust
assert_eq!(moult::singularize("ISBNs"), "ISBN");
assert_eq!(moult::pluralize("ID"), "IDs");
assert_eq!(moult::singularize("Territories"), "Territory");
assert_eq!(moult::pluralize("MOUSE"), "MICE");
assert_eq!(moult::singularize("ISBN"), "ISBN");
```

Acronyms stay upper case. A noun rule suffix added to a whole all-caps word is
lower case ("ISBNs", "BOXes"); an irregular plural follows the word
("CHILD" → "CHILDREN"). All-caps verbs take an upper-case suffix too
("LIVE" → "LIVES" and "LIVED", "DJ" → "DJS").

## Overrides

An `Inflector` adds caller-supplied pairs and invariant words. Its answers
take precedence over moult's own:

```rust
let inflector = moult::Inflector::builder()
    .pair("sku", "skus")
    .invariant("personnel")
    .build()
    .unwrap();
assert_eq!(inflector.pluralize("SKU"), "SKUs");
assert_eq!(inflector.singularize("personnel"), "personnel");
```

`third_person_singular(verb, form)` on the builder overrides a verb's present
form. It also registers the reverse verb lemma unless the two words are equal
(which keeps the verb unchanged):

```rust
let inflector = moult::Inflector::builder()
    .third_person_singular("can", "cans")
    .build()
    .unwrap();
assert_eq!(inflector.third_person_singular("Can"), "Cans");
assert_eq!(inflector.lemmatize("cans", moult::PartOfSpeech::Verb), "can");
```

`past_tense(verb, form)` and `past_participle(verb, form)` do the same for the
two past slots. An override form given as input is unchanged, and the form
reads back through `verb_readings` as that slot of the verb:

```rust
let inflector = moult::Inflector::builder()
    .past_tense("dream", "dreamt")
    .past_participle("dream", "dreamt")
    .build()
    .unwrap();
assert_eq!(inflector.past_tense("dream"), "dreamt");
assert_eq!(inflector.past_participle_phrase("dream on"), "dreamt on");
```

`build()` returns `Err(OverrideError)` for duplicate or conflicting overrides,
including `DuplicateThirdPerson`, `DuplicatePastTense` and
`DuplicatePastParticiple` for two overrides of the same verb in one slot. The
result is immutable and `Send + Sync`. The free functions behave like an
`Inflector` with no overrides.

## Unknown words

By default, a word that WordNet does not contain and that no dictionary-checked
rule reduces comes back unchanged from `singularize`. An acronym plural ("IDs",
"SKUs", "OSes") is still reduced, since that rule is structural. `pluralize`
and `is_noun` do not change with this option.

To have `singularize`, `third_person_singular`, `past_tense` and `past_participle` guess, opt in:

```rust
let inflector = moult::Inflector::builder()
    .guess_unknown(true)
    .build()
    .unwrap();
assert_eq!(inflector.singularize("microservices"), "microservice");
assert_eq!(inflector.third_person_singular("upsert"), "upserts");
assert_eq!(inflector.past_tense("dockerize"), "dockerized");
// The free functions never guess.
assert_eq!(moult::singularize("microservices"), "microservices");
assert_eq!(moult::third_person_singular("upsert"), "upsert");
assert_eq!(moult::past_tense("dockerize"), "dockerize");
```

The noun guess takes a few conservative rules, and only when the shortened word is
a WordNet noun or ends in one of four letters or more after at least two more
letters; "laches" and "elaps" stay. It is best-effort for words WordNet lacks
and can produce a non-word for a compound whose last part is a noun
("afterhours" → "afterhour"). Leave it off when outputs are shown to users
without review.

The verb guess applies the regular verb rules only to a word of at least four
lower-case ASCII letters with no verb lemma candidates. It refuses endings
`s` (except `ss`), `ed` and `ing`; guessed `-o` words take plain `-s`.
Known verbs have the same answer with or without this option.

The past guess uses the same gate and the regular rule, but never doubles a
consonant, and it refuses a word whose doubling it cannot know: one ending in
`c` ("panic" takes `k`), or in a single vowel and a consonant other than `w`,
`x` or `y` ("stop" doubles, "visit" does not). "upsert" gives "upserted";
"dedup" stays unchanged.

## Known words

`moult::is_noun` reports whether WordNet knows a word as a noun. It tells
"unchanged because the dictionary knows it" apart from "unchanged because
nothing does":

```rust
assert!(moult::is_noun("gas"));
assert!(!moult::is_noun("zorbit"));
```

## Phrases

`singularize`, `pluralize`, `third_person_singular`, `past_tense` and
`past_participle` read one word: input
that contains whitespace is returned unchanged, and `is_noun` is `false` for it.
For a noun phrase, use
`singularize_phrase` and `pluralize_phrase`. They inflect the last word with
the matching word function (so overrides, case handling and `guess_unknown`
apply) and keep the rest of the text byte for byte:

```rust
assert_eq!(moult::singularize_phrase("order lines"), "order line");
assert_eq!(moult::singularize_phrase("Order Lines"), "Order Line");
assert_eq!(moult::pluralize_phrase("dry dock"), "dry docks");
assert_eq!(moult::pluralize_phrase("  dry dock\n"), "  dry docks\n");
```

Only the last word changes, so a head-initial compound inflects the wrong
word: "attorney general" gives "attorney generals", not "attorneys general".
Splitting an identifier ("OrderLines", "farm_workers") and inflecting a
compound's head is the caller's job.

## Third person singular

`third_person_singular` forms the third person singular present of a verb
lemma (the form used with "he", "she" or "it"). It checks the input against
WordNet's verbs, including verbs listed only with capitals, and comes back
unchanged for an unknown verb unless `guess_unknown(true)` is set. It is also
an `Inflector` method.

Most verbs take `-s`. Consonant + `y` becomes `-ies`; `s`, `x`, `z`, `ch` and
`sh` take `-es`. A closed list of consonant + `o` verbs takes `-es` ("go",
"do", "echo", "veto"); others take `-s` ("demo", "solo"). The listed
exceptions are "be" → "is", "have" → "has", and the doubled forms
"degas" → "degasses", "gas" → "gasses", "nonplus" → "nonplusses",
"quiz" → "quizzes" and "whiz" → "whizzes". The hyphenated verbs that end in a
particle inflect their first element, as "log in" does in a phrase:
"log-in" → "logs-in" (past "logged-in"), "matt-up" → "matts-up" and
"white-out" → "whites-out". Modals (can, could, may, might, must, ought,
shall, should, will, would) stay unchanged; need and dare are ordinary verbs
here.

```rust
assert_eq!(moult::third_person_singular("carry"), "carries");
assert_eq!(moult::third_person_singular("have"), "has");
assert_eq!(moult::third_person_singular("go"), "goes");
assert_eq!(moult::third_person_singular("can"), "can");
assert_eq!(moult::third_person_singular("LIVE"), "LIVES");
assert_eq!(moult::third_person_singular("DJ"), "DJS");
assert_eq!(moult::pluralize("BOX"), "BOXes");
```

For a verb phrase, `third_person_singular_phrase` (also an `Inflector` method)
inflects the FIRST whitespace-separated word, because verb phrases are
head-initial. It uses the same overrides, case handling and `guess_unknown`
setting, and keeps everything around that word byte for byte:

```rust
assert_eq!(moult::third_person_singular_phrase("live in"), "lives in");
assert_eq!(moult::third_person_singular_phrase("take place in"), "takes place in");
assert_eq!(moult::third_person_singular_phrase("  carry out\n"), "  carries out\n");
```

It does not find a verb later in a phrase: choosing the verb when the phrase
does not start with it is the caller's job. Words ending in punctuation stay
unchanged. For the past tense and past participle, see the next section.

## Past tense and past participle

`past_tense` and `past_participle` form the two past slots of a verb lemma
(also `Inflector` methods). They check the input against WordNet's verbs and
come back unchanged for an unknown verb unless `guess_unknown(true)` is set (see
[Unknown words](#unknown-words)). Modals and "beware" are unchanged.

```rust
assert_eq!(moult::past_tense("take"), "took");
assert_eq!(moult::past_participle("take"), "taken");
assert_eq!(moult::past_tense("mentor"), "mentored");
assert_eq!(moult::past_tense("carry"), "carried");
assert_eq!(moult::past_tense("stop"), "stopped");
assert_eq!(moult::past_tense("be"), "was");
assert_eq!(moult::past_participle("be"), "been");
assert_eq!(moult::past_tense("can"), "can");
assert_eq!(moult::past_tense("LIVE"), "LIVED");
```

An irregular verb takes its forms from the policy tables; a curated choice
settles verbs with two correct forms ("dive" → "dived", "hang" → "hung"). Any
other WordNet verb takes the regular rule, and its participle equals its past.
The final consonant doubles when a closed list says so or when WordNet lists the
doubled form ("stop" → "stopped", "panic" → "panicked"), except after `l` and
for a short list of other verbs WordNet doubles in the British way, where the
spelling is American ("cancel" → "canceled", "travel" → "traveled", "benefit"
→ "benefited"). The British spellings are never the answer, but the forms lists
below include them, and `verb_readings` and `lemmatize` accept them
("cancelled" is a past of "cancel").

`past_tense_phrase` and `past_participle_phrase` inflect the FIRST
whitespace-separated word and keep the rest byte for byte, like
`third_person_singular_phrase`:

```rust
assert_eq!(moult::past_tense_phrase("take place in"), "took place in");
assert_eq!(moult::past_participle_phrase("  carry out\n"), "  carried out\n");
```

`past_tense_forms` and `past_participle_forms` list every accepted form of a
slot, the canonical one first, as an `InflectedForms` iterator (at most four
items, each with the input's case). Every item of a lower-case WordNet verb
reads back through `verb_readings` as that slot of the verb, except the
unchanged input of a modal, of "beware" or of a verb ending in punctuation
("o.d."); guessed forms of unknown words and forms of capitalised-only verbs do
not read back. An override form given as input lists only itself. Input that is
empty or contains whitespace gives no forms:

```rust
assert_eq!(moult::past_tense_forms("cancel").collect::<Vec<_>>(), ["canceled", "cancelled"]);
assert_eq!(moult::past_participle_forms("take").collect::<Vec<_>>(), ["taken"]);
assert!(moult::past_tense_forms("take place").is_empty());
```

## Lemmatization

`lemmatize` turns an inflected word into its dictionary form as a part of
speech you give it; `lemmas` and `lemmas_for` list the candidates:

```rust
use moult::PartOfSpeech::{Adjective, Verb};
assert_eq!(moult::lemmatize("made", Verb), "make");
assert_eq!(moult::lemmatize("Went", Verb), "Go");
assert_eq!(moult::lemmatize("better", Adjective), "good");

// Every reading of "saw": a noun, and two verb lemmas.
let found: Vec<_> = moult::lemmas("saw").map(|l| (l.text, l.pos)).collect();
assert_eq!(found.len(), 3);
```

- Candidates are checked against WordNet: each one is a lemma of the part of
  speech being produced, or an `Inflector` override. The input itself need not
  be listed ("hating" is not, yet gives "hate" and "hat"). A word for which no
  WordNet form, suffix rule or policy-listed verb form (`VERB_EXTRA_FORMS`)
  reaches a lemma has no candidates, and
  `lemmatize` returns it unchanged. Lemmas are never guessed.
- `lemmas` takes no part of speech and lists nouns, then verbs, adjectives and
  adverbs. That order is not a preference between parts of speech; use
  `lemmas_for` or `lemmatize` when you know the part of speech. Within one part
  of speech the order is preferred-first: the override, the curated choice,
  WordNet's forms, the suffix rules, then the word itself.
- `lemmatize` keeps the input's case ("Went" → "Go", "MADE" → "MAKE"), but
  `Lemma::text` is the lower-case dictionary entry.
- For nouns, `lemmatize` is exactly `singularize`.
- A lemma WordNet writes only with capitals ("African") is known and lists
  itself, but no suffix rule ever reaches one.
- `Inflector::builder().lemma(form, pos, lemma)` overrides a lemma for one
  part of speech. A noun override acts as a singular/plural pair, so it also
  changes `pluralize` for that lemma.
- For the third person singular present ("make" → "makes"), use
  `third_person_singular`; for "made", use `past_tense` and `past_participle`.
  `lemmatize` and `lemmas_for` recognise past forms, and
  [`verb_readings`](#verb-readings) says which form a spelling is.
- For verbs, `lemmas_for` also reaches a few forms WordNet does not list
  ("overate" → "overeat", "stricken" → "strike") from a policy table.

## Verb readings

`verb_readings` says which forms of a verb a spelling can be. Each reading is a
lemma and a set of forms: base, present (the present other than the third
person singular), third person singular, past, past participle and present
participle. `lemmatize` can tell you "took" and "taken" both belong to "take";
readings tell you "took" is the past and "taken" the past participle.

```rust
use moult::VerbForm::{self, *};
let forms = |word: &str| -> Vec<(&str, Vec<VerbForm>)> {
    moult::verb_readings(word).map(|r| (r.lemma, r.forms.iter().collect())).collect()
};
assert_eq!(forms("shown"), [("show", vec![PastParticiple])]);
assert_eq!(forms("took"), [("take", vec![Past])]);
assert_eq!(forms("walked"), [("walk", vec![Past, PastParticiple])]);
assert_eq!(forms("cut"), [("cut", vec![Base, Present, Past, PastParticiple])]);
assert_eq!(forms("saw"), [("see", vec![Past]), ("saw", vec![Base, Present])]);
assert!(moult::verb_readings("taked").is_empty());
```

The candidates and their order are those of `lemmas_for(word, Verb)`, minus any
with no reading. A pair listed in the policy table is exact; otherwise the
spelling's shape decides (`-ing`, the third person singular, `-ed`), and a verb
with irregular forms has no regular `-ed` reading, so "taked" has none. Nothing
is guessed, `guess_unknown` has no effect, one word goes in, and the lemma is
lower case. It is an `Inflector` method too.

Caveats:

- Readings are no more precise than the stem rules: "hated" is a past of "hate"
  and also of the verb "hat", because the rules do not double consonants.
- Person and number are not modelled: "was" and "were" are both past; "am" and
  "are" are both present.
- Readings recognise forms; [`past_tense`](#past-tense-and-past-participle)
  generates them ("make" → "made"). Readings accept British spellings the
  generators do not produce ("travelled").

## Senses

The `senses` feature is off by default. Enable it in `Cargo.toml`:

```toml
moult = { version = "0.8", features = ["senses"] }
```

`senses(lemma)` lists the senses WordNet gives a lemma, and
`senses_for(lemma, pos)` only those of one part of speech. A sense is a WordNet
synset: an id, a part of speech, a gloss (WordNet's definition) and member
lemmas, the synonyms that share the sense, including the lemma you looked up.

```rust
for sense in moult::senses("port").take(2) {
    println!("{} {:?}: {}", sense.id(), sense.part_of_speech(), sense.gloss());
    println!("    {}", sense.members().collect::<Vec<_>>().join(", "));
}
// oewn-08651532-n Noun: a place (seaport or airport) where people and merchandise can enter or leave a country
//     port
// oewn-07917065-n Noun: sweet dark-red dessert wine originally from Portugal
//     port, port wine
```

"port" has 14 senses: 5 noun, 8 verb and 1 adjective. A synonym lookup checks
the members of each sense, so the senses keep apart what a flat list of
synonyms would mix.

A sense id can be stored and resolved later with `sense`:

```rust
let id: moult::SynsetId = "oewn-06541210-n".parse()?;
let sense = moult::sense(id).unwrap();
assert_eq!(sense.members().collect::<Vec<_>>(), ["order", "purchase order"]);
```

`Sense::related()` gives the senses one WordNet relation away from a sense,
each with the relation that leads to it. The synonyms of "customer" are only
"client"; the words a thesaurus would add sit in the neighbouring senses:

```rust
use moult::PartOfSpeech::Noun;

let customer = moult::senses_for("customer", Noun).next().unwrap();
for related in customer.related().take(4) {
    let members = related.sense.members().collect::<Vec<_>>().join(", ");
    println!("{:?}: {members}", related.relation);
}
// Hypernym: consumer
// Hyponym: buyer, purchaser, emptor, vendee
// Hyponym: guest
// Hyponym: patron, frequenter
```

Four kinds of relation are read, and the related senses come in this order:
`Similar` (close in meaning; WordNet states it between adjectives and between
verbs), `Hypernym` (broader), `Hyponym` (narrower) and `AlsoSee`. Within a kind
they keep WordNet's order. The order is fixed, so a caller can use the list as
it comes, but it is not a ranking: moult does not score a related sense.
`Relation` is non-exhaustive, so a `match` on it needs a wildcard arm.

What the lookup does and does not do:

- The input is a lemma as WordNet writes it, matched whole and
  case-insensitively. It may contain spaces: `senses("purchase order")` has one
  sense, the one above, and `senses("Purchase ORDER")` gives the same. The
  input is never split, trimmed, inflected or lemmatized. Input that is not a
  WordNet lemma ("purchase orders", "zorbit") gives no senses; nothing is
  guessed.
- For inflected input, compose with the other functions:
  `lemmas_for("orders", Noun)` and then `senses_for` for each candidate, or
  `singularize_phrase("purchase orders")` and then `senses`.
- Order: noun senses, then verb, adjective (WordNet's adjective satellites
  count as adjectives) and adverb senses. Within a part of speech the order is
  Open English WordNet's sense order for the lemma: the order of the senses
  under its entry in the release. It is not a ranking by frequency, and moult
  does not choose between senses. Two cases join more than one entry: a
  spelling WordNet has in two cases ("state" and "State"; the lower-case
  one's senses come first), and the fifty or so lemmas with two entries in one
  part of speech (the noun "bass", a low voice and a fish; the entries follow
  one another in the order of the release).
- Related senses are one step away. `related()` on a related sense takes the
  next step; moult does not walk the hierarchy. Hypernym and hyponym mirror
  each other, and similar and also-see hold both ways. The pinned edition has
  no relation of its own for named instances: "Department of State" has
  "executive department" as a plain hypernym. A related sense is another
  synset, though a word can be a member of both ("respire" is in a sense of
  "breathe" and in the senses similar to it). A sense with none of the four
  relations gives nothing.
- Members and glosses come back exactly as WordNet writes them, in WordNet's
  case ("Department of State") and with multiword members ("purchase order")
  intact.
- The lookups are free functions and allocate nothing, except for input that
  is not ASCII or is longer than 64 bytes. `Inflector` overrides do not apply.

Ids are Open English WordNet synset ids, written `oewn-NNNNNNNN-p` where `p` is
the part of speech. `moult::WORDNET_EDITION` names the pinned edition ("2026");
store it beside an id. A new edition can remove an id, and then `sense` returns
`None`. A kept synset can gain or lose members or have its gloss edited. Across
the 2021 to 2026 editions no removed id was reused. Three of the four edition
changes removed 24 to 39 ids each; the 2025 edition, which cut the vocabulary
back, removed 13,134 of about 120,000. Each release that moves the pinned
edition lists the removed ids in [CHANGELOG.md](CHANGELOG.md).

WordNet's other relations (part and whole, topic, cause, antonyms, words
derived from one another), walks of more than one step, usage examples,
similarity scores and choosing a sense are not part of it.

## Cost

Measured for 0.8.0 with `cargo xtask size` (macOS arm64, rustc 1.98.1; numbers
vary by target and toolchain):

| Measure | Value |
|---|---|
| Release binary size delta, `singularize` + `pluralize` linked, stripped | +0.61 MB |
| Same, with `lemmatize` and `lemmas` also linked | +1.11 MB |
| Same, with `third_person_singular` and `verb_readings` also linked | +1.14 MB |
| Same, with `past_tense`, `past_participle` and their `_forms` also linked | +1.16 MB |
| Same, with the `senses` feature on and the lookup not called | +0.61 MB |
| First row, with `senses` also linked (feature on; members, no glosses) | +7.48 MB |
| The `senses` row, with `related()` also linked (relations, no glosses) | +11.03 MB |
| The `senses` row, with `gloss()` also linked (glosses, no relations) | +15.13 MB |
| Clean build time, `-p moult`, debug | 0.4 s |
| Clean build time, `-p moult`, release | 0.6 s |
| Clean build time, `-p moult --features senses`, debug | 0.6 s |
| Clean build time, `-p moult --features senses`, release | 0.9 s |
| `.crate` size | 6.64 MB (66.4% of the crates.io 10 MB limit) |
| Source size of `src/` | 19.20 MB |

The word tables are always compiled in, and the linker drops what a program
does not call. A program using only the noun functions does not link the verb,
adjective or adverb lemma tables: the noun-only cost is unchanged from 0.2.0.
`third_person_singular` and `verb_readings` add about 0.04 MB on top of
lemmatization, and the past functions another 0.02 MB.

With the `senses` feature off, the API, the binary size and the build time are
those of the crate without it. The sense tables ship in the package whether or
not the feature is on, so the `.crate` is 6.64 MB, 66.4% of the 10 MB
crates.io limit (0.43 MB before the sense tables, 5.66 MB in 0.7.0; the
relations table adds 0.97 MB). With the feature on, each table is linked by
the call that reads it. A program that calls `senses`, `senses_for` or `sense`
pays 6.87 MB of binary for the index and member tables (+7.48 MB against
+0.61 MB in the table). `related()` adds 3.55 MB for the relations table, and
`gloss()` adds 7.65 MB for the glosses; a program that calls both pays
about 18.1 MB for the sense tables, on top of the 0.61 MB of the noun
functions. A program that enables the feature but never calls the lookup
pays nothing, as the linker drops the tables: its binary is within 16 bytes of
the same program built with the feature off. A program that calls `senses` but
never `related()` does not link the relations table.

A lookup is a binary search in a table and allocates nothing. On an Apple M5
Pro, over every synset: `sense(id)` takes about 0.32 µs, `related()` about
0.72 µs before the first related sense is read, and each related sense read
about 0.36 µs more, the cost of resolving it. Reading all the related senses
of a sense takes 1.4 µs on average, for 1.9 related senses.

## Data

The tables in `src/data.rs` are generated from the Open English WordNet
2026 release pinned in [`data/MANIFEST.toml`](data/MANIFEST.toml), by URL and
SHA-256, and committed. The generator refuses to write the tables if the
download does not match the pinned hash. Moving to a later release is a
deliberate change, made separately from other work. `src/others.txt` lists the
words ending in `s` that WordNet lists only under parts of speech other than
noun, such as verbs, adjectives and adverbs ("perhaps", "besides", "alas"), so the opt-in unknown-word guess leaves them alone.

The sense lookup reads four more generated tables: `src/sense_index.txt`
(each lower-cased lemma, spaces kept, with the ids of its synsets),
`src/synsets.txt` (each synset id with its member lemmas), `src/glosses.txt`
(each synset id with its gloss) and `src/sense_relations.txt` (each synset id
with the ids of its related synsets). They come from the same pinned release, are
committed, and ship in the package whether or not the `senses` feature is on.

The verb tables `VERB_PARTS` (which forms a spelling moult already reaches can
be: a WordNet verb form, a regular spelling such as "showed", or the lemma
itself) and `VERB_EXTRA_FORMS` (spellings neither WordNet nor the suffix rules
reach, such as "overate") are hand-written policy in `src/policy.rs`, checked
against the data by the generator. They are Apache-2.0
code, not derived data, and nothing from them enters `src/data.rs`.

The past tables are hand-written policy in the same file: `PAST_CHOICE` (the
past and participle of a verb with more than one correct pair), `PAST_DOUBLE`
(verbs whose final consonant doubles though WordNet lists no doubled form),
`PAST_SINGLE` (verbs that stay single though WordNet lists a doubled form),
`PAST_DEFECTIVE` (verbs with no past, "beware") and `PAST_VARIANTS` (extra
accepted spellings listed by `_forms`). The generator checks them against the
data, and they are not derived from the AGID database used by the dev-only
differential.

## License

The code is licensed under [Apache-2.0](LICENSE). That includes the curated
policy lists in `src/policy.rs`, which are hand-written decisions and not
WordNet data.

The word tables and the sense tables are derived from Open English WordNet
and are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Attribution, the
exact derivation, and the Princeton WordNet 3.0 notice are in
[LICENSE-DATA](LICENSE-DATA).

## Development

The data generator and tooling live in the dev-only `xtask/` workspace member
and are never published. Commands run from the repository root:

```sh
cargo xtask report                  # policy counts; lists unclassified entries
cargo xtask gen-data                # regenerate src/data.rs from the pinned release
cargo xtask gen-data --check        # fail if the committed tables are stale
cargo xtask-inflect [--guess] < words.txt  # singularize/pluralize each line, as TSV (needs moult; see below)
cargo xtask-inflect --lemma < words.txt    # lemmatize each line, per part of speech (--lemma-candidates lists them)
cargo xtask-inflect --verb-readings < words.txt  # verb readings of each line
cargo xtask-inflect --past < words.txt           # past tense, participle and their forms, per line
cargo xtask size                    # binary and build-time cost
```

`cargo xtask-inflect` is an alias for `cargo run -p xtask --features inflect -- inflect`. The
`inflect` feature is the only path that compiles the moult crate into xtask, so the other commands
still build when `src/data.rs` is broken, and `gen-data` can repair it. Plain `cargo xtask inflect`
prints a pointer to the alias and exits non-zero.

CI runs `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`
and `cargo test --workspace` (which includes the acceptance cases in
`tests/cases.rs`), then clippy and the tests again with `--features senses`. It
also checks the packaged file list and size, builds and tests the crate on
Rust 1.70 (with and without `senses`), and runs the data check.

The NLTK differential in `tools/nltk-diff/` compares moult with NLTK's
WordNet lemmatizer on Princeton WordNet 3.0 (`--lemma` adds the verb, adjective
and adverb comparison: 99.49% of word/part-of-speech pairs agree over 322k
words, and every difference is bucketed in `DIFFERENCES.md`). The noun
comparison runs in the default mode
(`expected.tsv`) and with `guess_unknown(true)` (`expected-guess.tsv`). Its
results are in `tools/nltk-diff/DIFFERENCES.md`. Its word list includes the
host's `/usr/share/dict/words`; the committed expected files record that file's
SHA-256, and `--check` refuses to run against a different one. It is run with:

```sh
uv run --with nltk==3.9.2 python -I tools/nltk-diff/diff.py          # rewrite expected.tsv, expected-guess.tsv
uv run --with nltk==3.9.2 python -I tools/nltk-diff/diff.py --guess  # rewrite only expected-guess.tsv
uv run --with nltk==3.9.2 python -I tools/nltk-diff/diff.py --check  # fail if either would change
```

The AGID differential in `tools/agid-diff/` compares moult's verb readings (past
and past participle) and, since 0.6.0, its generated past tense and past
participle (`expected-past.tsv`) with the Automatically Generated Inflection
Database for every WordNet verb AGID covers. `--check` fails if either
comparison would change. It uses only the Python 3 standard library
(`python3 -I tools/agid-diff/diff.py [--check]`); results are in
`tools/agid-diff/DIFFERENCES.md`.

Changes are recorded in [CHANGELOG.md](CHANGELOG.md).
