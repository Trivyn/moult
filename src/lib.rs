//! English inflection and lemmatization checked against a dictionary.
//!
//! `moult` turns an English noun into its singular or plural form, forms the
//! third person singular present, past tense and past participle of a verb,
//! finds dictionary lemmas, and says which forms of a verb a spelling can be
//! ("shown" is the past participle of "show"). Suffix
//! rules alone over-fire ("waves" → "wafe", "police" → "polouse") or
//! under-fire ("analysis" → "analysi"). When singularizing, `moult` accepts a
//! suffix rule's output only when it is a noun [Open English WordNet] knows,
//! and it reads irregular forms from WordNet's own form list. Plural rules
//! form a plural from the word without such a check, since a plural is not a
//! lemma ("cat" → "cats"). Verb inflection checks the input against WordNet's
//! verb lemmas before forming its third person singular, past tense or past
//! participle. A word WordNet does
//! not contain comes back unchanged from [`singularize`],
//! [`third_person_singular`], [`past_tense`] or [`past_participle`] unless you opt
//! in to a conservative guess with [`InflectorBuilder::guess_unknown`]; the
//! free functions never guess.
//!
//! ```
//! assert_eq!(moult::singularize("waves"), "wave");
//! assert_eq!(moult::singularize("analysis"), "analysis");
//! assert_eq!(moult::pluralize("criterion"), "criteria");
//! assert_eq!(moult::singularize("ISBNs"), "ISBN");
//! ```
//!
//! [`singularize_phrase`] and [`pluralize_phrase`] do the same for a noun
//! phrase: they inflect its last word. [`third_person_singular_phrase`],
//! [`past_tense_phrase`] and [`past_participle_phrase`] inflect the first word
//! of a verb phrase (see [Phrases](#phrases)).
//!
//! The inflection functions return a [`Cow`]: [`Cow::Borrowed`] with the input
//! when the word comes back unchanged, so the common case allocates nothing.
//! [`is_noun`] tells "unchanged because the dictionary knows it" from
//! "unchanged because nothing does". An [`Inflector`] adds caller-supplied
//! overrides in front of everything below.
//!
//! The cargo feature `senses`, which is off by default, adds a lookup of the
//! WordNet senses of a lemma, each with its gloss and its synonyms (see
//! [Senses](#senses)).
//!
//! # Singularize
//!
//! A word resolves in this order; the first step that answers wins. Lookup
//! is case-insensitive.
//!
//! 0. **Overrides**: a plural given to an [`Inflector`] gives its singular;
//!    an override singular or invariant word is unchanged.
//! 1. **Not a word**: input of exactly one character ("s", "a", "I"), input
//!    that contains whitespace (see [`singularize_phrase`]), and input without
//!    a letter ("", "41") are unchanged.
//! 2. **Acronym plural**: an all-caps stem of at least two characters (digits
//!    allowed, at least one letter) followed by a lower-case `s`, or `es`
//!    after a stem ending in S, X, Z, CH or SH, gives the stem ("IDs" →
//!    "ID", "SKUs" → "SKU", "OSes" → "OS").
//! 3. **Invariant nouns**: a closed list of nouns whose plural is the
//!    singular, or that read as mass nouns ("data", "news", "series",
//!    "logistics"). Unchanged.
//! 4. **Irregular forms**, in this order: the supplement for pairs WordNet
//!    lacks ("people" → "person"); the curated choices for a word with more
//!    than one reading ("leaves" → "leaf", "men" → "man", "cola" kept); and
//!    WordNet's form list, minus the typos and non-plurals the policy
//!    excludes ("mice" → "mouse", "genus" → "genus"). A form equal to its
//!    lemma is unchanged.
//! 5. **Other part of speech**: a word WordNet lists only under parts of
//!    speech other than noun (verbs, adjectives, adverbs; WordNet files
//!    interjections such as "alas" as adverbs), and that ends in `s`
//!    ("perhaps", "sometimes", "alas"), is unchanged, unless a checked rule reduces it to a noun
//!    whose own plural, as step 4 and the plural rules of pluralize compute
//!    it, is exactly that word ("bats" → "bat", "nuts" → "nut"; "alas" stays,
//!    because the plural of "ala" is "alae"). It is a known word, so the
//!    guess never applies to it, and when unchanged it is not a noun:
//!    [`is_noun`] is `false`.
//! 6. **Checked rules**: the first suffix rule whose output is a WordNet
//!    noun of at least three characters ("waves" → "wave", "statuses" →
//!    "status", "policemen" → "policeman", "mitoses" → "mitosis"). Names
//!    that WordNet writes only with capitals are never a rule's output, and
//!    a `-men` word never reduces to a `-man` noun that takes `-s`
//!    ("dolmen" is not the plural of "dolman").
//! 7. **Known word**: a word in WordNet's nouns or names is already singular
//!    ("gas", "lens", "Kansas").
//! 8. **Unknown word**: a word no step above resolves is unchanged, and the
//!    free functions stop here. Only an [`Inflector`] built with
//!    [`guess_unknown(true)`](InflectorBuilder::guess_unknown) goes on to
//!    guess. It does so only for a word of at least four lower-case ASCII
//!    letters (capitalised words, and words with digits or symbols, are
//!    unchanged), with conservative unchecked rules, each accepted only when the
//!    result is a WordNet noun, or ends in a WordNet noun of at least four
//!    letters after at least two more letters ("microservices" →
//!    "microservice", "endpoints" → "endpoint", but "elaps" stays: "elap" is
//!    no word and "lap" is too short a head): `-ies` after a consonant
//!    becomes `-y`; `s`, `x`, `z`, `ch` or `sh` plus `es` loses the `es`;
//!    `-s` is dropped after a consonant or after `e`. Left unchanged: a word
//!    ending in an invariant noun of at least four letters ("superspecies",
//!    "subseries", "biomechanics"); a word ending in `-as`, `-is`, `-us`,
//!    `-ss`, `-os`, `-ys`, `-ics`, `-ities`, `-wards`, `-selves`, `-ops`, a
//!    vowel plus `-ses` ("moses"), `-sses` ("ulysses"), `-etes`
//!    ("kubernetes"), a taxon ending `-ales`, `-iformes`, `-ides`, or
//!    "facies". Leaving a word alone beats inventing a non-word. Everything
//!    else is unchanged. The guess is best-effort: it can still produce a
//!    non-word for a compound whose last part is a noun ("afterhours" →
//!    "afterhour"). [`pluralize`] and [`is_noun`] do not depend on it.
//!
//! # Pluralize
//!
//! 0. **Overrides**: an override singular gives its plural; an override
//!    plural or invariant word is unchanged.
//! 1. **Not a word**, as in singularize: unchanged (see
//!    [`pluralize_phrase`] for input that contains whitespace). So is a word
//!    that ends in a character that is not a letter or digit ("dock,",
//!    "C++"), which has no end to append a suffix to; "MP3" gives "MP3s".
//! 2. **Invariant nouns**, unchanged.
//! 3. **Already plural**, unchanged: an acronym plural ("IDs"); a word that
//!    steps 3 to 8 of singularize reduce to a different word ("glasses",
//!    "men", "gizmos"); a word WordNet lists only as another part of speech
//!    ("perhaps"); or a word that is not a WordNet noun and ends in
//!    `s` but not `ss` ("Kubernetes", "Athens"), unless it is a `-sis` word
//!    of at least five characters. That holds for every such word, including
//!    one the opt-in unknown-word guess of singularize refuses to strip, and
//!    whether or not that guess is on. It stops "glasses" becoming "glasseses".
//!    A WordNet noun is also unchanged when singularize keeps it, it ends in
//!    `s` but not `ss` after a consonant, `e`, a digit or an apostrophe (not
//!    after `a`, `i`, `o`, `u` or `y`, which end real singulars such as "bus"
//!    and "iris"), it is not a `-sis` word of at least five characters, and
//!    no list or WordNet form gives it a plural ("thanks", "clothes",
//!    "earnings", "1990s"). Nearly all are plural-only nouns, and `es`
//!    would invent a non-word. A closed list holds the real singulars of that
//!    shape, which take the regular plural ("lens" → "lenses", "summons" →
//!    "summonses", "yes" → "yeses").
//! 4. **Irregular forms**, in this order: the supplement ("person" →
//!    "people"); the curated choices ("brother" → "brothers", "stadium" →
//!    "stadiums", "gas" → "gases"); and WordNet's form list minus the
//!    excluded forms ("mouse" → "mice", "genus" → "genera").
//! 5. **Plural rules**: `-man` to `-men` for a WordNet noun that is not in
//!    the closed list of nouns where "man" is not the word ("policeman" →
//!    "policemen", but "human" → "humans"); `-ch` to `-chs` for a word in
//!    the closed list of nouns whose "ch" is not the sound in "church"
//!    ("stomach" → "stomachs", "monarch" → "monarchs", but "church" →
//!    "churches"); `-sis` to `-ses` for a word of at
//!    least five characters ("mitosis" → "mitoses"); consonant + `y` to
//!    `-ies`; `s`, `x`, `z`, `ch` and `sh` take `es`; anything else takes
//!    `s`. A `-o` or `-f` noun takes a plain `s` unless WordNet lists an
//!    `-oes` or `-ves` form.
//!
//! # Third person singular
//!
//! A verb resolves in this order; the first step that answers wins. Lookup
//! is case-insensitive.
//!
//! 0. **Overrides**: a verb given to
//!    [`InflectorBuilder::third_person_singular`] gives its form; an override
//!    form is unchanged. A verb equal to its form means unchanged.
//! 1. **Not a word**: input of one character, input containing whitespace,
//!    input without a letter, or a word not ending in a letter or digit is
//!    unchanged (see [`third_person_singular_phrase`] for phrases).
//! 2. **Modals**, unchanged: can, could, may, might, must, ought, shall,
//!    should, will and would. Need and dare are ordinary verbs here.
//! 3. **Listed forms**: be → is, degas → degasses, gas → gasses, have → has,
//!    nonplus → nonplusses, quiz → quizzes and whiz → whizzes. The hyphenated
//!    verbs that end in a particle inflect their first element, as their
//!    spaced spellings do in a phrase: log-in → logs-in, matt-up → matts-up
//!    and white-out → whites-out (and, in the past, "logged-in", "matted-up",
//!    "whited-out").
//! 4. **Known verb**: a WordNet verb or capitalised-only verb takes the suffix
//!    rules. Consonant + `y` becomes `-ies` ("carry" → "carries"); `s`, `x`,
//!    `z`, `ch` or `sh` takes `-es`; consonant + `o` takes `-es` only in a
//!    closed list ("go" → "goes", "echo" → "echoes"). Anything else takes
//!    `-s` ("live" → "lives", "boo" → "boos", "demo" → "demos").
//! 5. **Unknown**, unchanged unless [`guess_unknown(true)`](InflectorBuilder::guess_unknown)
//!    is set. Then the rules apply only to a word of at least four lower-case
//!    ASCII letters with no verb candidates from that inflector's
//!    [`lemmas_for`], and not ending in `s` (except `ss`), `ed` or `ing`.
//!    Guessed `-o` words take plain `-s`. Known verb forms such as "lives"
//!    and "lived" stay unchanged. Leaving a word alone beats inventing a
//!    non-word; the free functions never guess.
//!
//! Every result keeps the input's case, including upper-case suffixes for
//! all-caps verbs. The result is [`Cow::Borrowed`] exactly when unchanged.
//!
//! ```
//! assert_eq!(moult::third_person_singular("carry"), "carries");
//! assert_eq!(moult::third_person_singular("LIVE"), "LIVES");
//! assert_eq!(moult::third_person_singular("be"), "is");
//! ```
//!
//! With the free functions, `lemmatize(third_person_singular(v), Verb) == v`
//! holds for every lower-case WordNet verb except 9 spelling variants that
//! [`lemmatize`] canonicalises: ax → axe, poleax → poleaxe, caddy → caddie,
//! chevy and chivvy → chivy, programme → program, stymie → stymy,
//! swop → swap, whizz → whiz. The 23 capitalised-only verbs that take a
//! suffix (Americanize, French, DJ, …) inflect but do not round-trip, because
//! no suffix rule of `lemmatize` reaches a capitalised-only lemma. Verbs ending
//! in punctuation (nol.pros., o.d., wildin', g.i., o.k.) come back unchanged.
//!
//! # Past tense and past participle
//!
//! [`past_tense`] and [`past_participle`] form the two past slots of a verb
//! ("take" → "took", "taken"; "mentor" → "mentored" for both). The spelling is
//! American ("cancel" → "canceled", "travel" → "traveled"). The British
//! spellings are never the answer, but the forms lists below include them, and
//! [`verb_readings`] and [`lemmatize`] accept them ("cancelled" reads as a past
//! of "cancel"). A verb resolves in
//! this order, per slot; the first step that answers wins. Lookup is
//! case-insensitive.
//!
//! 0. **Overrides**: a form given to [`InflectorBuilder::past_tense`] or
//!    [`InflectorBuilder::past_participle`] answers for its verb. An override
//!    form given as input is unchanged.
//! 1. **Not a word**: input of one character, input containing whitespace,
//!    input without a letter, or a word not ending in a letter or digit is
//!    unchanged (see [`past_tense_phrase`] for phrases).
//! 2. **Modals and defective verbs**, unchanged: can, could, may, might, must,
//!    ought, shall, should, will, would, and "beware".
//! 3. **Listed forms**: a verb with a curated choice (`PAST_CHOICE`) takes the
//!    choice for the slot ("dive" → "dived", "hang" → "hung", "be" → "was" and
//!    "been"). Otherwise a verb with exactly one verb-form policy row for the
//!    slot (`VERB_PARTS`, `VERB_EXTRA_FORMS`) takes it ("take" → "took" and
//!    "taken", "overeat" → "overate").
//! 4. **Known verb** with no past rows: a WordNet verb or capitalised-only
//!    verb takes the regular rule, and the participle equals the past. A final
//!    `e` takes `d`; consonant + `y` becomes `-ied` ("carry" → "carried");
//!    anything else takes `ed`. The final consonant is doubled ("stop" →
//!    "stopped"; a final `c` becomes `ck`: "panic" → "panicked") when the verb
//!    is in the closed doubling list (`PAST_DOUBLE`), or when WordNet lists the
//!    doubled form, the verb does not end in `l` and is not in the closed
//!    single list (`PAST_SINGLE`). So "cancel" and "travel" stay single.
//! 5. **Unknown**, unchanged unless
//!    [`guess_unknown(true)`](InflectorBuilder::guess_unknown) is set. Then the
//!    third person singular guess gate applies (at least four lower-case ASCII
//!    letters, no verb lemma candidates, not ending in `s` except `ss`, `ed` or
//!    `ing`), the regular rule forms the past, and a word is refused when
//!    doubling cannot be told from its spelling: one ending in `c`, or in a
//!    single vowel and a consonant other than `w`, `x` or `y`. The guess never
//!    doubles ("dockerize" → "dockerized", "upsert" → "upserted", but "dedup" stays).
//!
//! Every result keeps the input's case, including upper-case suffixes for
//! all-caps verbs ("LIVE" → "LIVED"). The result is [`Cow::Borrowed`] exactly
//! when unchanged.
//!
//! ```
//! assert_eq!(moult::past_tense("take"), "took");
//! assert_eq!(moult::past_participle("take"), "taken");
//! assert_eq!(moult::past_tense("mentor"), "mentored");
//! assert_eq!(moult::past_tense("be"), "was");
//! assert_eq!(moult::past_participle("be"), "been");
//! assert_eq!(moult::past_tense("cancel"), "canceled");
//! assert_eq!(moult::past_tense("can"), "can");
//! assert_eq!(moult::past_tense("LIVE"), "LIVED");
//! assert_eq!(moult::past_tense_phrase("take place in"), "took place in");
//! ```
//!
//! [`past_tense_forms`] and [`past_participle_forms`] list every form of the
//! slot as [`InflectedForms`], the canonical one first, each with the input's
//! case, no duplicates and at most four items. A verb with past rows lists its
//! choice, then its rows of the slot. Any other known verb lists its canonical
//! form, then WordNet's doubled form where the canonical one is single (the
//! British "cancelled"), then its `PAST_VARIANTS` rows. An override comes
//! first; an override form given as input lists only itself. Every item of a
//! lower-case WordNet verb reads back through [`verb_readings`] as that slot of
//! the verb, except the unchanged input of a modal, of "beware" or of a verb
//! ending in punctuation ("o.d."). A guessed
//! form of an unknown word (`guess_unknown`) and a form of a capitalised-only
//! verb ("Americanize") do not read back, as with [`third_person_singular`]. Input that is empty or contains whitespace
//! gives no forms; any other input gives at least one, the input itself when it
//! is unchanged.
//!
//! ```
//! let forms: Vec<_> = moult::past_tense_forms("cancel").collect();
//! assert_eq!(forms, ["canceled", "cancelled"]);
//! assert_eq!(moult::past_participle_forms("take").collect::<Vec<_>>(), ["taken"]);
//! assert!(moult::past_tense_forms("take place").is_empty());
//! ```
//!
//! The choices between correct forms and the spellings WordNet does not list
//! are hand-written policy (`PAST_CHOICE`, `PAST_DOUBLE`, `PAST_SINGLE`,
//! `PAST_DEFECTIVE`, `PAST_VARIANTS` and the verb-form tables); the generated
//! tables stay WordNet-only. The generator checks the policy against these
//! rules.
//!
//! # Phrases
//!
//! [`singularize_phrase`] and [`pluralize_phrase`] find the last run of
//! non-whitespace characters ([`char::is_whitespace`], so U+00A0 counts) and
//! inflect it with the word function of the same [`Inflector`], so overrides,
//! case handling and [`guess_unknown`](InflectorBuilder::guess_unknown) apply.
//! The text before and after it is kept byte for byte. Input with no
//! whitespace behaves exactly like the word function, and empty or
//! all-whitespace input is unchanged. The result is [`Cow::Borrowed`] when it
//! equals the input.
//!
//! ```
//! assert_eq!(moult::singularize_phrase("order lines"), "order line");
//! assert_eq!(moult::singularize_phrase("  Order Lines\n"), "  Order Line\n");
//! assert_eq!(moult::pluralize_phrase("dry dock"), "dry docks");
//! ```
//!
//! [`third_person_singular_phrase`] instead inflects the first run of
//! non-whitespace characters, with the same whitespace and borrowing contract.
//! "live in" gives "lives in", and "  carry out\n" gives "  carries out\n".
//! [`past_tense_phrase`] and [`past_participle_phrase`] do the same with the
//! past forms ("take place in" gives "took place in" and "taken place in").
//! A phrase whose first word is not its verb is inflected wrongly; choosing
//! the verb is the caller's job.
//!
//! Only the last word changes in the noun functions, so a head-initial
//! compound inflects the wrong word: "attorney general" gives "attorney
//! generals", not "attorneys general".
//!
//! # Lemmatize
//!
//! [`lemmatize`] turns an inflected word into its dictionary form as a given
//! [`PartOfSpeech`] ("made" → "make" as a verb, "better" → "good" as an
//! adjective and "well" as an adverb). [`lemmas`] and [`lemmas_for`] list every
//! reading of a word as [`Lemma`] values: lower-case dictionary entries, each
//! with its part of speech. For a verb, adjective or adverb, the case-kept
//! result of `lemmatize` ("Went" → "Go", "MADE" → "MAKE") is the first
//! candidate with the input's case pattern applied; candidates themselves are
//! lower case. For a noun, `lemmatize` is [`singularize`] (see below), which
//! can also apply the acronym rule and the opt-in unknown-word guess.
//!
//! Every candidate is a dictionary lemma (a noun or name of WordNet for the
//! noun reading; a lemma of that part of speech for the others) or an
//! [`Inflector`] override; the input itself need not be listed ("hating"
//! gives "hate" and "hat"). A known lemma lists itself, so a word with no
//! candidates is one that no WordNet form, suffix rule, policy-listed verb
//! form (`VERB_EXTRA_FORMS`) or override connects to a lemma of that part of
//! speech.
//!
//! The candidates of one part of speech come in this order, and a lemma
//! repeated as the same part of speech keeps its first position:
//!
//! 1. the [`Inflector`]'s override ([`InflectorBuilder::lemma`]);
//! 2. the curated choice for a form with more than one reading ("lay" → "lay"
//!    as a verb, which is also the past tense of "lie");
//! 3. the forms WordNet lists ("made" → "make", "better" → "good", "found" →
//!    "find"), in table order, then, for verbs, the few forms the policy
//!    adds that WordNet does not list ("overate" → "overeat");
//! 4. the suffix rules, when the stem is a lemma of that part of speech:
//!    `-ies`, `-ied` and `-ying` ("carries", "carried", "dying"), `-es` and
//!    `-s`, `-ed` and `-ing` to the stem or to the stem plus `e` or without a
//!    doubled consonant ("hating" → "hate", "stopped" → "stop"), and `-ier`,
//!    `-iest`, `-er` and `-est` for adjectives ("later" → "late"). Adverbs have
//!    no rule;
//! 5. the word itself, when it is a lemma of that part of speech ("modest").
//!
//! Lemmas WordNet writes only with capitals ("Americanize" as a verb,
//! "African" as an adjective, "OK" as an adverb) are treated as for nouns,
//! where they are names: they are known, so they list themselves (as
//! lower-case text) and are the lemma of a form WordNet lists for them, but
//! no suffix rule ever reaches one.
//!
//! [`lemmas`] lists the nouns, then the verbs, adjectives and adverbs. That
//! order carries no preference between parts of speech; the caller knows the
//! part of speech and uses [`lemmas_for`] or [`lemmatize`]. For example
//! `lemmas("saw")` has "saw" as a noun, "see" as a verb and "saw" as a verb.
//!
//! The nouns are [`singularize`]: [`lemmatize`] with [`PartOfSpeech::Noun`] is
//! exactly `singularize`. When `singularize` reaches a noun or name of the
//! dictionary through its checked steps (overrides first), that word is the
//! first noun candidate. Where its answer is a word that is not in WordNet's
//! nouns or names (a word the policy lists keep, such as "ellipses"), it is
//! not a candidate, so a word can have no noun candidate and still come back
//! from `singularize` unchanged. The other noun readings follow: other
//! WordNet forms, the irregular pairs, rule results that are nouns, and the
//! word itself when it is a noun or name ("axes" lists "axis", then "ax" and
//! "axe"). There are no acronym or guessed candidates.
//!
//! A word the lists, forms and rules do not connect to a lemma has no
//! candidates, and `lemmatize` returns it unchanged; a lemma lists itself,
//! whatever its length ("a" is a noun lemma, "10" an adjective lemma). The
//! functions take one word: empty input, and input that contains whitespace,
//! has no candidates. The suffix rules have minimum lengths, and stem rules for
//! verbs and adjectives read ASCII words of at most 64 bytes. An [`Inflector`]
//! can override a lemma per part of speech with [`InflectorBuilder::lemma`]; a
//! noun lemma override acts as the singular/plural pair it states.
//!
//! The result ([`Lemmas`]) has fixed storage and its candidate text is
//! borrowed from the tables and the [`Inflector`]. Looking up an ASCII word of
//! at most 64 bytes allocates nothing for verbs, adjectives and adverbs. The
//! noun reading allocates a temporary `String` when a suffix rule of
//! [`singularize`] fires, and a longer or non-ASCII word allocates a
//! lower-cased lookup key (as [`singularize`] does).
//!
//! ```
//! use moult::PartOfSpeech::{Adverb, Verb};
//! assert_eq!(moult::lemmatize("running", Verb), "run");
//! assert_eq!(moult::lemmatize("hating", Verb), "hate");
//! assert_eq!(moult::lemmatize("MADE", Verb), "MAKE");
//! assert_eq!(moult::lemmatize("better", Adverb), "well");
//! ```
//!
//! # Verb readings
//!
//! [`verb_readings`] says what a verb spelling can be. A [`VerbReading`] is a
//! lemma (lower case, like [`Lemma::text`]) and the [`VerbForms`] set of forms
//! the spelling can be as a form of that lemma: [`Base`](VerbForm::Base),
//! [`Present`](VerbForm::Present) (the present other than the third person
//! singular: "take", "am", "are"),
//! [`ThirdPersonSingular`](VerbForm::ThirdPersonSingular),
//! [`Past`](VerbForm::Past), [`PastParticiple`](VerbForm::PastParticiple) and
//! [`PresentParticiple`](VerbForm::PresentParticiple). The candidates and their
//! order are those of [`lemmas_for`] with [`PartOfSpeech::Verb`], minus any
//! candidate with no reading. A word can have several readings ("saw" is a
//! past of "see", and the base or present of "saw").
//!
//! Each candidate lemma `L` of the lower-cased word `K` resolves in this order:
//!
//! 1. **Listed pair**: a row for `(L, K)` in the policy's `VERB_PARTS` table is
//!    exact: its forms are the answer, and nothing is added. This is where the
//!    irregular and zero-change verbs live ("took" is only a past, "shown"
//!    only a past participle, "cut" is base, present, past and past
//!    participle). A form WordNet does not list ("overate" for "overeat")
//!    comes from the extension layer, `VERB_EXTRA_FORMS`, which is looked up
//!    next and is exact in the same way.
//! 2. **Shape**: otherwise, `K == L` is base and present; `K` ending in `ing`
//!    (and not `L`) is a present participle; `K` equal to the inflector's own
//!    [`third_person_singular`] of `L` (overrides included) is a third person
//!    singular; and `K` ending in `ed` (and not `L`) is a past and a past
//!    participle, **unless** `L` has any past or past participle row in either
//!    table. That blocking rule stops "taked" reading as a past of "take", and
//!    is why a verb with irregular forms also lists its regular ones
//!    ("showed", "hanged").
//! 3. A candidate whose result is empty is left out: "taked" has no readings.
//!
//! Nothing is guessed. Every lemma is a [`lemmas_for`] candidate, so it is a
//! WordNet verb or an [`Inflector`] override, and the
//! [`guess_unknown`](InflectorBuilder::guess_unknown) setting never adds a
//! reading. The function takes one word: input that contains whitespace has no
//! readings. Lookup is case-insensitive, and [`VerbReading::lemma`] is lower
//! case. `VERB_EXTRA_FORMS` is the only source of verb spellings that neither
//! WordNet's forms nor the suffix rules reach; the generated tables stay
//! WordNet-only.
//!
//! ```
//! use moult::VerbForm::{self, *};
//! let forms = |word: &str| -> Vec<(&str, Vec<VerbForm>)> {
//!     moult::verb_readings(word).map(|r| (r.lemma, r.forms.iter().collect())).collect()
//! };
//! assert_eq!(forms("shown"), [("show", vec![PastParticiple])]);
//! assert_eq!(forms("took"), [("take", vec![Past])]);
//! assert_eq!(forms("walked"), [("walk", vec![Past, PastParticiple])]);
//! assert_eq!(forms("cut"), [("cut", vec![Base, Present, Past, PastParticiple])]);
//! assert_eq!(forms("saw"), [("see", vec![Past]), ("saw", vec![Base, Present])]);
//! assert_eq!(forms("Shown"), forms("shown"));
//! assert!(moult::verb_readings("taked").is_empty());
//! assert!(moult::verb_readings("took the").is_empty());
//! ```
//!
//! Known limitations. Readings are no more precise than the stem rules behind
//! [`lemmas_for`]: "hated" is a past of "hate" and also reads as a past of the
//! verb "hat", because those rules do not know about consonant doubling.
//! Person and number are not modelled: "was" and "were" are both
//! [`Past`](VerbForm::Past), and "am" and "are" are both
//! [`Present`](VerbForm::Present). The readings recognise forms; they do not
//! generate them ("make" gives no "made"; see
//! [Past tense and past participle](#past-tense-and-past-participle)).
//! A past tense or past participle override of an [`Inflector`] gives its form
//! the matching [`Past`](VerbForm::Past) or
//! [`PastParticiple`](VerbForm::PastParticiple) reading of its verb.
//!
//! # Senses
//!
//! The sense lookup is behind the cargo feature `senses`, which is off by
//! default. A build without the feature has none of the items of this
//! section.
//!
//! A [`Sense`] is one WordNet synset: a set of lemmas that share one meaning.
//! It has an id (a [`SynsetId`], written "oewn-06541210-n"), a
//! [`PartOfSpeech`], a gloss ("a commercial document used to request someone
//! to supply something …") and its member lemmas ("order", "purchase order").
//! The members are the synonyms of one another in that sense. A word with
//! several meanings has one sense for each: "order" has 15 as a noun, among
//! them the command, the sequence and the purchase order, and each has its
//! own members.
//!
//! [`senses`] lists every sense of a lemma, and [`senses_for`] those of one
//! part of speech. The whole input is matched against WordNet's lemmas,
//! case-insensitively. A lemma may be several words ("purchase order"), so
//! these functions take input that contains spaces, unlike the rest of the
//! crate. The input is never trimmed, split, inflected or lemmatized, and
//! nothing is guessed: "orders", " order" and a word WordNet does not contain
//! have no senses.
//!
//! ```
//! # #[cfg(feature = "senses")] {
//! use moult::PartOfSpeech::Verb;
//! let order: Vec<_> = moult::senses("order").collect();
//! assert_eq!(order.len(), 24);
//! assert_eq!(order[0].id().to_string(), "oewn-07183274-n");
//! assert_eq!(order[0].members().collect::<Vec<_>>(), ["order"]);
//! assert_eq!(order[6].members().collect::<Vec<_>>(), ["order", "purchase order"]);
//! assert!(order[6].gloss().starts_with("a commercial document"));
//! assert_eq!(moult::senses_for("order", Verb).count(), 9);
//! assert_eq!(moult::senses("Purchase Order").next(), Some(order[6]));
//! assert!(moult::senses("orders").next().is_none());
//! assert!(moult::senses("qwzzx").next().is_none());
//! # }
//! ```
//!
//! The senses come in WordNet's order: the noun senses first, then the verb,
//! adjective and adverb senses, and within a part of speech the order WordNet
//! gives the lemma's senses. That is Open English WordNet's sense order: the
//! order of the senses under the lemma's entry in the release, which carries
//! no other sense number. So the first sense [`senses_for`] gives is WordNet's
//! first sense of the lemma in that part of speech. Most of that order
//! follows the sense numbering of Princeton WordNet, which goes by frequency
//! only where usage counts exist. It is not a ranking, and the crate does not
//! choose a sense.
//!
//! Two cases join the senses of more than one WordNet entry. Where WordNet
//! has a spelling in two cases ("state", and "State" for the Department of
//! State), one lookup gives the senses of both; within a part of speech,
//! those of the spelling that is already lower case come first. Where
//! WordNet has two entries for one spelling in one part of speech (the noun
//! "bass" is a low voice in one and a fish in the other; there are about
//! fifty such lemmas), the senses of the first entry in the release come
//! first, then those of the next, each in its own order.
//!
//! [`Sense::members`] and [`Sense::gloss`] return WordNet's text unchanged. A
//! member keeps WordNet's case and may be several words; the looked-up lemma
//! is one of the members, and every member is a lemma that [`senses`] finds
//! the same sense under.
//!
//! A [`SynsetId`] is WordNet's own id and is made to be stored. It displays
//! as WordNet writes it, parses back from that text, and [`sense`] resolves
//! it to its [`Sense`]. Within one edition of WordNet an id always names the
//! same synset; [`WORDNET_EDITION`] says which edition the tables hold. A
//! release of this crate that moves to another edition can change what a
//! stored id gives: the synset can be gone, and [`sense`] then returns
//! `None`; or it can have gained or lost members, or have an edited gloss.
//!
//! ```
//! # #[cfg(feature = "senses")] {
//! use moult::SynsetId;
//! let stored = "oewn-06541210-n";
//! let id: SynsetId = stored.parse().unwrap();
//! let sense = moult::sense(id).unwrap();
//! assert_eq!(sense.id().to_string(), stored);
//! assert_eq!(sense.members().collect::<Vec<_>>(), ["order", "purchase order"]);
//! assert_eq!(moult::WORDNET_EDITION, "2026");
//! # }
//! ```
//!
//! [`Sense::related`] gives the senses one WordNet relation away from a
//! sense, each with its [`Relation`]. The synonyms of "customer" are only
//! "client"; "buyer", "patron" and "shopper" are members of narrower senses,
//! and "consumer" of a broader one. Four kinds of relation are read: similar
//! (close in meaning, between adjectives and between verbs), hypernym
//! (broader), hyponym (narrower) and also-see. The related senses come in
//! that order, and within a kind in the order WordNet lists them. The order
//! is fixed and is
//! not a ranking: the crate does not score a related sense or choose among
//! them. It is one step only; calling [`Sense::related`] on a related sense
//! takes the next. Hypernym and hyponym mirror each other, and similar and
//! also-see hold both ways, so each related sense has the first one among its
//! own related senses. WordNet's other relations, antonyms and derived words
//! among them, are not read.
//!
//! ```
//! # #[cfg(feature = "senses")] {
//! use moult::PartOfSpeech::Noun;
//! use moult::Relation;
//! let customer = moult::senses_for("customer", Noun).next().unwrap();
//! assert_eq!(customer.members().collect::<Vec<_>>(), ["customer", "client"]);
//!
//! let mut broader = Vec::new();
//! let mut narrower = Vec::new();
//! for related in customer.related() {
//!     match related.relation {
//!         Relation::Hypernym => broader.extend(related.sense.members()),
//!         Relation::Hyponym => narrower.extend(related.sense.members()),
//!         _ => {}
//!     }
//! }
//! assert_eq!(broader, ["consumer"]);
//! assert_eq!(narrower[..5], ["buyer", "purchaser", "emptor", "vendee", "guest"]);
//! assert!(narrower.contains(&"patron") && narrower.contains(&"shopper"));
//! # }
//! ```
//!
//! For inflected input, find the lemma first and look that up. [`lemmas_for`]
//! gives the lemmas of one word, and [`singularize_phrase`] the singular of a
//! noun phrase:
//!
//! ```
//! # #[cfg(feature = "senses")] {
//! use moult::PartOfSpeech::Noun;
//! let lemma = moult::lemmas_for("orders", Noun).first().unwrap();
//! assert_eq!(lemma.text, "order");
//! assert_eq!(moult::senses_for(lemma.text, lemma.pos).count(), 15);
//!
//! let phrase = moult::singularize_phrase("purchase orders");
//! assert_eq!(phrase, "purchase order");
//! assert_eq!(moult::senses(&phrase).count(), 1);
//! # }
//! ```
//!
//! The lookups are binary searches in tables compiled into the program, and
//! they allocate nothing, except a lower-cased key for input that is not
//! ASCII or is longer than 64 bytes. The tables cost binary size only when
//! they are used, and each is linked by the call that reads it: about 6.9 MB
//! for a program that calls [`senses`], [`senses_for`] or [`sense`], about
//! 3.6 MB more for one that also calls [`Sense::related`], and about 7.6 MB
//! more for one that also calls [`Sense::gloss`]. A program that calls none of
//! them links no sense table, and a build without the feature does not compile
//! them at all.
//!
//! # Case
//!
//! Inflection keeps the input's case pattern. The characters of the
//! input are kept over the parts of the word that do not change ("Mothers-in-Law"
//! → "Mother-in-Law"). A
//! capitalised word stays capitalised ("Mice" → "Mouse", "Person" →
//! "People"). An all-caps word stays upper case where the word is rewritten
//! ("MOUSE" → "MICE", "TERRITORY" → "TERRITORIES") and for an irregular or
//! listed plural ("CHILD" → "CHILDREN", "OX" → "OXEN"), but a rule suffix
//! added to the whole word is lower case, as acronym plurals are written
//! ("ISBN" → "ISBNs", "BOX" → "BOXes"). A plural that is the word plus `s` or
//! `es`, whether it came from a rule, WordNet or an override, counts as such a
//! suffix ("OS" → "OSes", an override "SKU" → "SKUs"); an override plural of
//! any other shape follows the word's case. Verbs always follow the input's
//! case, including the suffix: "LIVE" → "LIVES", unlike "BOX" → "BOXes";
//! "CARRY" → "CARRIES", "BE" → "IS", "LIVE" → "LIVED" and "TAKE" → "TOOK".
//! All-caps capitalised-only verbs take an upper-case suffix too ("DJ" →
//! "DJS"). Candidate lemmas
//! ([`Lemma::text`]) and [`VerbReading::lemma`] are lower-case dictionary keys.
//! The members and gloss of a sense ([Senses](#senses)) are WordNet's text in
//! WordNet's case ("Department of State"), whatever the case of the input.
//!
//! [`singularize`], [`pluralize`], [`third_person_singular`], [`past_tense`]
//! and [`past_participle`] read a single word; the phrase functions inflect the
//! last word of a noun phrase or the first word of a verb phrase.
//! Splitting an identifier ("OrderLines", "farm_workers") and inflecting a
//! head-initial compound's head ("attorney general") is the caller's job.
//! The sense lookup ([Senses](#senses)) is the one exception to the
//! single-word rule: it matches its whole input, spaces included, against a
//! WordNet lemma ("purchase order").
//!
//! [Open English WordNet]: https://en-word.net/

// Without the `senses` feature the sense items do not exist, so their links in
// the text above lead to the section that describes them.
#![cfg_attr(
    not(feature = "senses"),
    doc = "
[`Relation`]: #senses
[`Sense`]: #senses
[`Sense::gloss`]: #senses
[`Sense::members`]: #senses
[`Sense::related`]: #senses
[`SynsetId`]: #senses
[`WORDNET_EDITION`]: #senses
[`sense`]: #senses
[`senses`]: #senses
[`senses_for`]: #senses"
)]
#![no_std]

extern crate alloc;

use alloc::borrow::Cow;

mod case;
mod data;
mod inflected_forms;
mod inflector;
mod lemma;
mod lookup;
mod past;
mod policy;
mod pos;
mod resolve;
mod rules;
#[cfg(feature = "senses")]
mod sense;
mod verb;
mod verb_form;
mod verb_reading;

pub use inflected_forms::InflectedForms;
pub use inflector::{Inflector, InflectorBuilder, OverrideError};
pub use lemma::{Lemma, Lemmas};
pub use pos::PartOfSpeech;
#[cfg(feature = "senses")]
pub use sense::{
    sense, senses, senses_for, ParseSynsetIdError, RelatedSense, RelatedSenses, Relation, Sense,
    SenseMembers, Senses, SynsetId, WORDNET_EDITION,
};
pub use verb_form::{VerbForm, VerbForms};
pub use verb_reading::{VerbReading, VerbReadings};

/// The inflector with no overrides, behind the free functions.
static DEFAULT: Inflector = Inflector::new();

/// The singular form of the English noun `word`.
///
/// Returns [`Cow::Borrowed`] with the input when the word is unchanged. The
/// order of resolution is in the [crate documentation](crate). Input that
/// contains whitespace is returned unchanged; use [`singularize_phrase`] for a
/// phrase.
///
/// ```
/// assert_eq!(moult::singularize("Territories"), "Territory");
/// assert_eq!(moult::singularize("gas"), "gas");
/// assert!(matches!(moult::singularize("gas"), std::borrow::Cow::Borrowed(_)));
/// ```
pub fn singularize(word: &str) -> Cow<'_, str> {
    DEFAULT.singularize(word)
}

/// The plural form of the English noun `word`.
///
/// Returns [`Cow::Borrowed`] with the input when the word is unchanged, which
/// includes a word that already reads as a plural. The order of resolution is
/// in the [crate documentation](crate). Input that contains whitespace is
/// returned unchanged; use [`pluralize_phrase`] for a phrase.
///
/// ```
/// assert_eq!(moult::pluralize("quiz"), "quizzes");
/// assert_eq!(moult::pluralize("glasses"), "glasses");
/// ```
pub fn pluralize(word: &str) -> Cow<'_, str> {
    DEFAULT.pluralize(word)
}

/// The third person singular present of the English verb `verb`.
///
/// Returns [`Cow::Borrowed`] with the input when unchanged. Resolution is in
/// [Third person singular](crate#third-person-singular). Input containing
/// whitespace is unchanged; use [`third_person_singular_phrase`] for a phrase.
///
/// ```
/// assert_eq!(moult::third_person_singular("live"), "lives");
/// assert_eq!(moult::third_person_singular("Live"), "Lives");
/// assert_eq!(moult::third_person_singular("be"), "is");
/// assert_eq!(moult::third_person_singular("go"), "goes");
/// assert_eq!(moult::third_person_singular("can"), "can");
/// assert_eq!(moult::third_person_singular("qwzzx"), "qwzzx");
/// assert!(matches!(moult::third_person_singular("qwzzx"), std::borrow::Cow::Borrowed(_)));
/// ```
pub fn third_person_singular(verb: &str) -> Cow<'_, str> {
    DEFAULT.third_person_singular(verb)
}

/// The third person singular present of `phrase`: its first word is
/// inflected and everything around it is kept byte for byte.
///
/// The first word is the first run of non-whitespace characters. Returns
/// [`Cow::Borrowed`] when unchanged, including empty or all-whitespace input.
/// Choosing a phrase whose first word is its verb is the caller's job.
/// See [Phrases](crate#phrases).
///
/// ```
/// assert_eq!(moult::third_person_singular_phrase("live in"), "lives in");
/// assert_eq!(moult::third_person_singular_phrase("take place in"), "takes place in");
/// assert_eq!(moult::third_person_singular_phrase("belong to"), "belongs to");
/// assert_eq!(moult::third_person_singular_phrase("  carry out\n"), "  carries out\n");
/// ```
pub fn third_person_singular_phrase(phrase: &str) -> Cow<'_, str> {
    DEFAULT.third_person_singular_phrase(phrase)
}

/// The past tense of the English verb `verb`.
///
/// Returns [`Cow::Borrowed`] with the input when unchanged, and keeps the
/// input's case ("LIVE" → "LIVED"). Resolution is in
/// [Past tense and past participle](crate#past-tense-and-past-participle). The
/// spelling is American ("canceled"). Input containing whitespace is
/// unchanged; use [`past_tense_phrase`] for a phrase and [`past_tense_forms`]
/// for every accepted form.
///
/// ```
/// assert_eq!(moult::past_tense("take"), "took");
/// assert_eq!(moult::past_tense("Mentor"), "Mentored");
/// assert_eq!(moult::past_tense("stop"), "stopped");
/// assert_eq!(moult::past_tense("cancel"), "canceled");
/// assert_eq!(moult::past_tense("be"), "was");
/// assert_eq!(moult::past_tense("can"), "can");
/// assert_eq!(moult::past_tense("qwzzx"), "qwzzx");
/// assert!(matches!(moult::past_tense("qwzzx"), std::borrow::Cow::Borrowed(_)));
/// ```
pub fn past_tense(verb: &str) -> Cow<'_, str> {
    DEFAULT.past_tense(verb)
}

/// The past participle of the English verb `verb`.
///
/// The contract is that of [`past_tense`]; resolution is in
/// [Past tense and past participle](crate#past-tense-and-past-participle).
/// Use [`past_participle_phrase`] for a phrase and [`past_participle_forms`]
/// for every accepted form.
///
/// ```
/// assert_eq!(moult::past_participle("take"), "taken");
/// assert_eq!(moult::past_participle("walk"), "walked");
/// assert_eq!(moult::past_participle("be"), "been");
/// assert_eq!(moult::past_participle("WRITE"), "WRITTEN");
/// assert_eq!(moult::past_participle("can"), "can");
/// ```
pub fn past_participle(verb: &str) -> Cow<'_, str> {
    DEFAULT.past_participle(verb)
}

/// The past tense of `phrase`: its first word is inflected and everything
/// around it is kept byte for byte.
///
/// The first word is the first run of non-whitespace characters. Returns
/// [`Cow::Borrowed`] when unchanged, including empty or all-whitespace input.
/// Choosing a phrase whose first word is its verb is the caller's job. See
/// [Phrases](crate#phrases).
///
/// ```
/// assert_eq!(moult::past_tense_phrase("take place in"), "took place in");
/// assert_eq!(moult::past_tense_phrase("  carry out\n"), "  carried out\n");
/// ```
pub fn past_tense_phrase(phrase: &str) -> Cow<'_, str> {
    DEFAULT.past_tense_phrase(phrase)
}

/// The past participle of `phrase`: its first word is inflected and
/// everything around it is kept byte for byte.
///
/// Whitespace handling and the `Cow` contract are those of
/// [`past_tense_phrase`].
///
/// ```
/// assert_eq!(moult::past_participle_phrase("take place in"), "taken place in");
/// assert_eq!(moult::past_participle_phrase("  show up\n"), "  shown up\n");
/// ```
pub fn past_participle_phrase(phrase: &str) -> Cow<'_, str> {
    DEFAULT.past_participle_phrase(phrase)
}

/// Every past tense form of `verb`, the canonical one first.
///
/// An [`InflectedForms`] iterator of [`Cow`] strings with the input's case.
/// The first item is [`past_tense`]'s answer; the others are the accepted
/// variants, such as the British doubled spelling. Every item of a
/// lower-case WordNet verb reads back through [`verb_readings`] as a past of
/// the verb; the [crate docs](crate#past-tense-and-past-participle) list the exceptions. Input that is empty or
/// contains whitespace gives no forms. See
/// [Past tense and past participle](crate#past-tense-and-past-participle).
///
/// ```
/// let forms: Vec<_> = moult::past_tense_forms("Travel").collect();
/// assert_eq!(forms, ["Traveled", "Travelled"]);
/// assert_eq!(moult::past_tense_forms("take").collect::<Vec<_>>(), ["took"]);
/// assert!(moult::past_tense_forms("take place").is_empty());
/// ```
pub fn past_tense_forms(verb: &str) -> InflectedForms<'_> {
    DEFAULT.past_tense_forms(verb)
}

/// Every past participle form of `verb`, the canonical one first.
///
/// The contract is that of [`past_tense_forms`], for the past participle.
///
/// ```
/// assert_eq!(moult::past_participle_forms("take").collect::<Vec<_>>(), ["taken"]);
/// assert_eq!(
///     moult::past_participle_forms("cancel").collect::<Vec<_>>(),
///     ["canceled", "cancelled"]
/// );
/// ```
pub fn past_participle_forms(verb: &str) -> InflectedForms<'_> {
    DEFAULT.past_participle_forms(verb)
}

/// The singular form of the English noun phrase `phrase`: its last word is
/// singularized and the rest is kept as it was.
///
/// The last word is the last run of non-whitespace characters; the text
/// around it is kept byte for byte. Returns [`Cow::Borrowed`] with the input
/// when the result equals it. A head-initial compound ("attorney general")
/// inflects the wrong word, and splitting identifiers is the caller's job.
/// See [Phrases](crate#phrases).
///
/// ```
/// assert_eq!(moult::singularize_phrase("order lines"), "order line");
/// assert_eq!(moult::singularize_phrase("Order Lines"), "Order Line");
/// assert!(matches!(
///     moult::singularize_phrase("order line"),
///     std::borrow::Cow::Borrowed(_)
/// ));
/// ```
pub fn singularize_phrase(phrase: &str) -> Cow<'_, str> {
    DEFAULT.singularize_phrase(phrase)
}

/// The plural form of the English noun phrase `phrase`: its last word is
/// pluralized and the rest is kept as it was.
///
/// Whitespace handling, the `Cow` contract and the head-initial limitation
/// are those of [`singularize_phrase`].
///
/// ```
/// assert_eq!(moult::pluralize_phrase("dry dock"), "dry docks");
/// assert_eq!(moult::pluralize_phrase("  order line\n"), "  order lines\n");
/// assert_eq!(moult::pluralize_phrase("attorney general"), "attorney generals");
/// ```
pub fn pluralize_phrase(phrase: &str) -> Cow<'_, str> {
    DEFAULT.pluralize_phrase(phrase)
}

/// Whether `word` is a noun Open English WordNet knows: a noun or name in the
/// word lists, or a word the invariant list, the irregular forms or the
/// checked rules reduce to a noun. The opt-in unknown-word guess does not
/// count: `false` means no dictionary-checked noun reading was found. It is
/// `false` for input that contains whitespace.
///
/// ```
/// assert!(moult::is_noun("mice"));
/// assert!(!moult::is_noun("blorps"));
/// ```
pub fn is_noun(word: &str) -> bool {
    DEFAULT.is_noun(word)
}

/// Every lemma `word` can be read as, in each part of speech, as lower-case
/// dictionary entries. The order is in [Lemmatize](crate#lemmatize). The
/// result is empty for input that contains whitespace and for a word no list,
/// form or rule connects to a lemma.
///
/// ```
/// use moult::PartOfSpeech;
/// let found: Vec<(&str, PartOfSpeech)> =
///     moult::lemmas("running").map(|l| (l.text, l.pos)).collect();
/// assert!(found.contains(&("run", PartOfSpeech::Verb)));
/// assert!(moult::lemmas("qwzzx").is_empty());
/// ```
pub fn lemmas(word: &str) -> Lemmas<'static> {
    DEFAULT.lemmas(word)
}

/// The lemmas of `word` as one part of speech, in the order of [`lemmas`].
///
/// ```
/// use moult::PartOfSpeech::{Adjective, Adverb};
/// assert_eq!(moult::lemmas_for("better", Adjective).first().map(|l| l.text), Some("good"));
/// assert_eq!(moult::lemmas_for("better", Adverb).first().map(|l| l.text), Some("well"));
/// ```
pub fn lemmas_for(word: &str, pos: PartOfSpeech) -> Lemmas<'static> {
    DEFAULT.lemmas_for(word, pos)
}

/// Each verb lemma `word` can be a form of, with the forms it can be as that
/// lemma's form, in the order of [`lemmas_for`] with [`PartOfSpeech::Verb`].
/// See [`Inflector::verb_readings`] and
/// [Verb readings](crate#verb-readings).
///
/// ```
/// use moult::VerbForm;
/// let readings: Vec<_> = moult::verb_readings("saw").map(|r| r.lemma).collect();
/// assert_eq!(readings, ["see", "saw"]);
/// let shown = moult::verb_readings("shown").first().unwrap();
/// assert_eq!(shown.lemma, "show");
/// assert_eq!(shown.forms.iter().collect::<Vec<_>>(), [VerbForm::PastParticiple]);
/// ```
pub fn verb_readings(word: &str) -> VerbReadings<'static> {
    DEFAULT.verb_readings(word)
}

/// The lemma of `word` as the part of speech `pos`, with the case of the
/// input, or the word itself when it has none. For [`PartOfSpeech::Noun`] this
/// is [`singularize`]. Returns [`Cow::Borrowed`] with the input when it is
/// unchanged.
///
/// ```
/// use moult::PartOfSpeech::{Adjective, Noun, Verb};
/// assert_eq!(moult::lemmatize("made", Verb), "make");
/// assert_eq!(moult::lemmatize("Went", Verb), "Go");
/// assert_eq!(moult::lemmatize("better", Adjective), "good");
/// assert_eq!(moult::lemmatize("mice", Noun), "mouse");
/// assert!(matches!(moult::lemmatize("qwzzx", Verb), std::borrow::Cow::Borrowed(_)));
/// ```
pub fn lemmatize(word: &str, pos: PartOfSpeech) -> Cow<'_, str> {
    DEFAULT.lemmatize(word, pos)
}

#[cfg(test)]
mod table_tests;
