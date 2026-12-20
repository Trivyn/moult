//! Tests over the whole generated tables and the policy lists. They live
//! inside the crate because the tables are `pub(crate)`.

extern crate std;

use alloc::borrow::Cow;
use alloc::vec::Vec;
use std::string::String;

use crate::lookup::contains;
use crate::{data, pluralize, policy, singularize, PartOfSpeech};

fn nouns() -> impl Iterator<Item = &'static str> {
    data::NOUNS.lines()
}

fn is_invariant(word: &str) -> bool {
    policy::INVARIANT.binary_search(&word).is_ok()
}

fn is_noun_lemma(word: &str) -> bool {
    contains(data::NOUNS, word)
}

fn is_strictly_sorted<T: Ord>(items: &[T]) -> bool {
    items.windows(2).all(|w| w[0] < w[1])
}

#[test]
fn singularize_never_invents_a_non_word() {
    let bad: Vec<String> = nouns()
        .filter_map(|l| {
            let s = singularize(l);
            (s != l && !is_noun_lemma(&s)).then(|| std::format!("{l} -> {s}"))
        })
        .collect();
    assert!(
        bad.is_empty(),
        "singularize left the noun list:\n{}",
        bad.join("\n")
    );
}

// Lemmas whose plural does not singularize back to them, by design. The test
// below fails on any lemma that is not listed here, and on any listed lemma
// that now round-trips, so the lists stay exact.

/// The plural is itself a noun that singularize leaves alone: plural-only and
/// `-ics` nouns ("pants", "ethics"), and pairs where WordNet lists the plural as
/// a lemma ("corp", "datum" to an invariant "data").
const PLURAL_IS_OWN_SINGULAR: &[&str] = &[
    "acoustic",
    "aesthetic",
    "auspex",
    "auspice",
    "bellow",
    "candelabrum",
    "ceramic",
    "chasse",
    "cheval-de-frise",
    "cinerarium",
    "corp",
    "crossroad",
    "datum",
    "dermatoglyphic",
    "dialectic",
    "djinni",
    "djinny",
    "dynamic",
    "ellipse",
    "ellipsis",
    "ephemeron",
    "esthetic",
    "ethic",
    "eyeglass",
    "graffito",
    "heroic",
    "hypochondrium",
    "hysteric",
    "inning",
    "isometric",
    "jean",
    "leu",
    "mean",
    "mechanic",
    "mew",
    "optic",
    "pant",
    "pharmaceutic",
    "physic",
    "plier",
    "poove",
    "pragmatic",
    "propaedeutic",
    "pubis",
    "pyrotechnic",
    "rich",
    "shamble",
    "shear",
    "shittah",
    "short",
    "signora",
    "specie",
    "stamen",
    "static",
    "sunglass",
    "therapeutic",
    "thrip",
    "trivium",
    "trouser",
];
/// The plural reduces to a different singular of the same word: a variant
/// spelling ("axe" and "ax", "caddy" and "caddie", "annexe" and "annex") or a
/// homograph with another lemma ("basis", "bases", "base"; "leave", "leaves",
/// "leaf"). Pluralizing one spelling and singularizing the result lands on the
/// other by design.
const PLURAL_READS_AS_SIBLING: &[&str] = &[
    "adz",
    "aery",
    "annexe",
    "anomy",
    "asbestos",
    "assagai",
    "aunty",
    "axe",
    "bacchant",
    "basis",
    "battle-ax",
    "beany",
    "bedesman",
    "benny",
    "bize",
    "blintze",
    "bogy",
    "bolshy",
    "booty",
    "breakax",
    "broadax",
    "burnouse",
    "buss",
    "caddy",
    "cartouch",
    "cattie",
    "chilly",
    "cicatrice",
    "cohoe",
    "cooky",
    "cooly",
    "cowry",
    "crosse",
    "darky",
    "deary",
    "dicky",
    "doggy",
    "dogy",
    "eclipsis",
    "entozoan",
    "epizoan",
    "eyry",
    "faery",
    "fesse",
    "floozy",
    "frijole",
    "galactosis",
    "gendarmery",
    "goony",
    "grannie",
    "grotesquery",
    "hanky",
    "hippy",
    "hoagy",
    "honky",
    "junky",
    "kelpy",
    "ketosis",
    "kiddy",
    "knobkerry",
    "largess",
    "leave",
    "lense",
    "lit",
    "loony",
    "marquise",
    "masse",
    "meany",
    "missis",
    "mollie",
    "monas",
    "nooky",
    "orach",
    "organdy",
    "pantie",
    "paralipsis",
    "paraphrasis",
    "pavis",
    "pickax",
    "pinche",
    "pinky",
    "pixy",
    "plectron",
    "plowman",
    "poleax",
    "prothalamium",
    "punky",
    "quicky",
    "revery",
    "roomy",
    "sharpy",
    "signior",
    "sise",
    "smoothy",
    "softy",
    "stogy",
    "stymy",
    "synapsis",
    "syringe",
    "towny",
    "weirdy",
    "yeshivah",
];

#[test]
fn round_trip_holds_except_for_the_allowlist() {
    assert!(is_strictly_sorted(PLURAL_IS_OWN_SINGULAR));
    assert!(is_strictly_sorted(PLURAL_READS_AS_SIBLING));
    let listed = |l: &str| {
        PLURAL_IS_OWN_SINGULAR.binary_search(&l).is_ok()
            || PLURAL_READS_AS_SIBLING.binary_search(&l).is_ok()
    };
    let (mut new_failures, mut stale) = (Vec::new(), Vec::new());
    for l in nouns() {
        if l.len() < 3 || is_invariant(l) || singularize(l) != l {
            continue;
        }
        let p = pluralize(l);
        let round_trips = singularize(&p) == l;
        match (round_trips, listed(l)) {
            (false, false) => new_failures.push(std::format!("{l} -> {p} -> {}", singularize(&p))),
            (true, true) => stale.push(l),
            _ => {}
        }
    }
    assert!(
        new_failures.is_empty(),
        "new round-trip failures:\n{}",
        new_failures.join("\n")
    );
    assert!(
        stale.is_empty(),
        "allowlisted but round-trips now: {stale:?}"
    );
}

#[test]
fn third_person_round_trip_holds_except_for_spelling_variants() {
    use PartOfSpeech::Verb;
    // Spelling variants whose inflected forms lemmatize to a canonical spelling.
    let expected = [
        ("ax", "axe"),            // ax canonicalises to axe.
        ("caddy", "caddie"),      // caddy canonicalises to caddie.
        ("chevy", "chivy"),       // chevy canonicalises to chivy.
        ("chivvy", "chivy"),      // chivvy canonicalises to chivy.
        ("poleax", "poleaxe"),    // poleax canonicalises to poleaxe.
        ("programme", "program"), // programme canonicalises to program.
        ("stymie", "stymy"),      // stymie canonicalises to stymy.
        ("swop", "swap"),         // swop canonicalises to swap.
        ("whizz", "whiz"),        // whizz canonicalises to whiz.
    ];
    // Capitalised-only verbs ("Americanize", "French", "DJ") inflect, but no
    // suffix rule of lemmatize reaches a capitalised-only lemma, so none of
    // them round-trips. Those ending in punctuation ("g.i.", "o.k.") are kept
    // unchanged and so lemmatize to themselves.
    for v in data::VERB_NAMES.lines() {
        let form = crate::third_person_singular(v);
        let kept = !v.ends_with(char::is_alphanumeric);
        assert_eq!(form == v, kept, "{v} -> {form}");
        assert_eq!(crate::lemmatize(&form, Verb) == v, kept, "{v} -> {form}");
    }
    let mut failures = Vec::new();
    for v in data::VERBS.lines() {
        let form = crate::third_person_singular(v);
        // Unchanged: the modals WordNet lists as verbs, and verbs ending in
        // punctuation ("nol.pros.", "o.d.", "wildin'"), which have no end to
        // append a suffix to.
        let kept = matches!(v, "can" | "will") || !v.ends_with(char::is_alphanumeric);
        assert_eq!(form == v, kept, "{v} -> {form}");
        let lemma = crate::lemmatize(&form, Verb);
        if lemma != v {
            failures.push((v, lemma.into_owned()));
        }
    }
    failures.sort_unstable();
    let expected: Vec<(&str, String)> = expected
        .iter()
        .map(|&(v, lemma)| (v, lemma.into()))
        .collect();
    assert_eq!(failures, expected, "third person round-trip failures");
}

#[test]
fn every_consonant_o_verb_is_classified() {
    // Mirror the generator check so cargo test alone catches policy drift.
    let bad: Vec<&str> = data::VERBS
        .lines()
        .filter(|v| {
            v.strip_suffix('o').is_some_and(|stem| {
                stem.chars()
                    .last()
                    .is_some_and(|c| c.is_ascii_lowercase() && !"aeiou".contains(c))
            })
        })
        .filter(|v| !policy::O_ES.contains(v) && !policy::O_S.contains(v))
        .collect();
    assert!(bad.is_empty(), "unclassified consonant + o verbs: {bad:?}");
}

#[test]
fn pluralize_never_yields_an_excluded_form() {
    let bad: Vec<String> = nouns()
        .filter_map(|l| {
            let p = pluralize(l);
            policy::EXCLUDED_FORMS
                .binary_search(&(l, &*p))
                .is_ok()
                .then(|| std::format!("{l} -> {p}"))
        })
        .collect();
    assert!(
        bad.is_empty(),
        "excluded forms produced:\n{}",
        bad.join("\n")
    );
}

#[test]
fn unchanged_words_are_borrowed() {
    for l in nouns() {
        let s = singularize(l);
        assert_eq!(matches!(s, Cow::Borrowed(_)), s == l, "singularize({l})");
        let p = pluralize(l);
        assert_eq!(matches!(p, Cow::Borrowed(_)), p == l, "pluralize({l})");
    }
    for w in policy::INVARIANT {
        assert!(matches!(pluralize(w), Cow::Borrowed(_)), "{w}");
        assert!(matches!(singularize(w), Cow::Borrowed(_)), "{w}");
    }
    for w in ["glasses", "men", "IDs", "Kubernetes", "", "s", "two words"] {
        assert!(matches!(pluralize(w), Cow::Borrowed(_)), "{w}");
    }
}

fn well_formed_lines(table: &str) {
    assert!(table.ends_with('\n'));
    let lines: Vec<&str> = table.lines().collect();
    assert!(lines.iter().all(|l| !l.is_empty()), "blank line");
    assert!(
        lines
            .iter()
            .all(|l| **l == *l.to_lowercase() && l.trim() == *l),
        "not lower case or padded"
    );
    assert!(is_strictly_sorted(&lines), "unsorted or duplicate");
}

#[test]
fn word_tables_are_well_formed() {
    well_formed_lines(data::NOUNS);
    well_formed_lines(data::NAMES);
    let overlap: Vec<&str> = data::NAMES.lines().filter(|n| is_noun_lemma(n)).collect();
    assert!(overlap.is_empty(), "in both NOUNS and NAMES: {overlap:?}");
}

#[test]
fn form_tables_are_sorted() {
    assert!(is_strictly_sorted(data::FORM_TO_LEMMA));
    // LEMMA_TO_PLURAL is a permutation of FORM_TO_LEMMA's indices, ordered by
    // (lemma, form).
    let index = data::LEMMA_TO_PLURAL;
    assert_eq!(index.len(), data::FORM_TO_LEMMA.len());
    let mut seen = std::vec![false; index.len()];
    for &i in index {
        let slot = &mut seen[usize::from(i)];
        assert!(!*slot, "index {i} repeated");
        *slot = true;
    }
    let by_lemma: Vec<(&str, &str)> = index
        .iter()
        .map(|&i| {
            let (form, lemma) = data::FORM_TO_LEMMA[usize::from(i)];
            (lemma, form)
        })
        .collect();
    assert!(is_strictly_sorted(&by_lemma));
    // rows_by_lemma finds exactly the rows a linear scan finds.
    for &(lemma, _) in by_lemma.iter().step_by(7) {
        let found: Vec<(&str, &str)> = crate::lookup::rows_by_lemma(lemma).collect();
        let scan: Vec<(&str, &str)> = data::FORM_TO_LEMMA
            .iter()
            .copied()
            .filter(|&(_, l)| l == lemma)
            .collect();
        assert_eq!(found, scan, "{lemma}");
    }
    assert_eq!(crate::lookup::rows_by_lemma("zzzz-none").count(), 0);
}

#[test]
fn policy_lists_are_sorted_without_duplicate_keys() {
    assert!(is_strictly_sorted(policy::INVARIANT));
    assert!(is_strictly_sorted(policy::MAN_REGULAR));
    assert!(is_strictly_sorted(policy::CH_REGULAR));
    assert!(is_strictly_sorted(policy::S_REGULAR));
    assert!(is_strictly_sorted(policy::EXCLUDED_FORMS));
    assert!(is_strictly_sorted(policy::SINGULAR_CHOICE));
    assert!(is_strictly_sorted(policy::PLURAL_CHOICE));
    for table in [policy::SINGULAR_CHOICE, policy::PLURAL_CHOICE] {
        let keys: Vec<&str> = table.iter().map(|r| r.0).collect();
        assert!(is_strictly_sorted(&keys), "duplicate key");
    }
    // IRREGULAR is scanned, so order is free, but no key may repeat.
    for (name, side) in [("singular", 0), ("plural", 1)] {
        let mut keys: Vec<&str> = policy::IRREGULAR
            .iter()
            .map(|r| if side == 0 { r.0 } else { r.1 })
            .collect();
        keys.sort_unstable();
        assert!(is_strictly_sorted(&keys), "duplicate IRREGULAR {name}");
    }
}

#[test]
fn contains_agrees_with_a_linear_scan() {
    let words: Vec<&str> = nouns().collect();
    let scan = |w: &str| words.contains(&w);
    for w in words.iter().step_by(97) {
        assert!(contains(data::NOUNS, w) && scan(w), "{w}");
        for extra in ["s", "x", "-"] {
            let longer = std::format!("{w}{extra}");
            assert_eq!(contains(data::NOUNS, &longer), scan(&longer), "{longer}");
        }
        let shorter = &w[..w.len() - 1];
        assert_eq!(contains(data::NOUNS, shorter), scan(shorter), "{shorter}");
    }
    for w in ["", "a", "zzzzzz", "0", "~", "\u{e9}"] {
        assert_eq!(contains(data::NOUNS, w), scan(w), "{w:?}");
    }
}

#[test]
fn others_table_is_well_formed() {
    let words: Vec<&str> = data::OTHERS.lines().collect();
    assert!(!words.is_empty() && data::OTHERS.ends_with('\n'));
    assert!(is_strictly_sorted(&words), "OTHERS is sorted and unique");
    for w in &words {
        assert!(w.ends_with('s'), "{w} does not end in s");
        assert_eq!(*w, w.to_lowercase(), "{w} is not lower case");
        assert!(!contains(data::NOUNS, w), "{w} is also a noun");
        assert!(!contains(data::NAMES, w), "{w} is also a name");
        // Step 5 precedes the checked rules: an OTHERS word is unchanged and
        // not a noun, or it is the plural of the noun it reduces to.
        let sing = singularize(w);
        if sing == *w {
            assert!(!crate::is_noun(w), "{w} reads as a noun");
        } else {
            assert!(crate::is_noun(w), "{w} reduces but is not a noun");
            assert_eq!(pluralize(&sing), *w, "{w} -> {sing} is not its plural");
        }
        assert_eq!(pluralize(w), *w, "{w} changed by pluralize");
    }
}

/// Whether WordNet, IRREGULAR or PLURAL_CHOICE lists a plural for `lemma`.
fn has_listed_plural(lemma: &str) -> bool {
    policy::IRREGULAR.iter().any(|&(s, _)| s == lemma)
        || policy::PLURAL_CHOICE
            .binary_search_by(|&(k, _)| k.cmp(lemma))
            .is_ok()
        || crate::lookup::rows_by_lemma(lemma)
            .any(|(form, l)| policy::EXCLUDED_FORMS.binary_search(&(l, form)).is_err())
}

#[test]
fn pluralize_leaves_plural_shaped_nouns_alone() {
    let (mut kept, mut s_regular) = (0, 0);
    let mut vowel_changed = 0;
    for l in nouns() {
        if singularize(l) != l || is_invariant(l) {
            continue;
        }
        let plural = pluralize(l);
        if !crate::rules::has_plural_shape(l) {
            // The vowel + s singulars ("bus", "status", "iris") keep their -es.
            let vowel_s = l.ends_with('s') && l[..l.len() - 1].ends_with(['a', 'i', 'o', 'u', 'y']);
            if vowel_s && plural != l {
                vowel_changed += 1;
            }
            continue;
        }
        if policy::S_REGULAR.contains(&l) {
            s_regular += 1;
            assert_eq!(plural, crate::rules::regular_plural(l), "{l}");
        } else if !has_listed_plural(l) {
            kept += 1;
            assert_eq!(plural, l, "{l} is plural-shaped with no plural");
        }
    }
    assert_eq!(s_regular, policy::S_REGULAR.len());
    // The same figure `cargo xtask report` prints for the plural-shaped
    // lemmas pluralize leaves unchanged.
    assert_eq!(kept, 418, "plural-only nouns");
    // Guards the vowel + s singulars: the count is the 0.1.0 measurement.
    assert!(
        vowel_changed >= 1369,
        "only {vowel_changed} vowel + s changed"
    );
    for (word, want) in [("bus", "buses"), ("status", "statuses"), ("iris", "irises")] {
        assert_eq!(pluralize(word), want);
    }
}

type LemmaTables = [(
    PartOfSpeech,
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
); 3];

/// Per part of speech: the lower-case lemmas, the capitalised-only lemmas and
/// the listed forms.
fn lemma_pos() -> LemmaTables {
    [
        (
            PartOfSpeech::Verb,
            data::VERBS,
            data::VERB_NAMES,
            data::VERB_FORMS,
        ),
        (
            PartOfSpeech::Adjective,
            data::ADJECTIVES,
            data::ADJECTIVE_NAMES,
            data::ADJECTIVE_FORMS,
        ),
        (
            PartOfSpeech::Adverb,
            data::ADVERBS,
            data::ADVERB_NAMES,
            data::ADVERB_FORMS,
        ),
    ]
}

/// Whether `text` is a dictionary lemma of `pos`: an entry of the part of
/// speech's list or of its capitalised-only list; for nouns, of NOUNS or NAMES.
fn is_lemma_of(text: &str, pos: PartOfSpeech) -> bool {
    match pos {
        PartOfSpeech::Verb => contains(data::VERBS, text) || contains(data::VERB_NAMES, text),
        PartOfSpeech::Adjective => {
            contains(data::ADJECTIVES, text) || contains(data::ADJECTIVE_NAMES, text)
        }
        PartOfSpeech::Adverb => contains(data::ADVERBS, text) || contains(data::ADVERB_NAMES, text),
        _ => contains(data::NOUNS, text) || contains(data::NAMES, text),
    }
}

/// Every word the lemma tests probe for `pos`: its lemmas and listed forms.
fn lemma_inputs(pos: PartOfSpeech) -> Vec<&'static str> {
    let mut out: Vec<&str> = Vec::new();
    for (p, words, names, forms) in lemma_pos() {
        if p == pos {
            out.extend(words.lines());
            out.extend(names.lines());
            out.extend(forms.iter().map(|&(form, _)| form));
        }
    }
    if pos == PartOfSpeech::Noun {
        out.extend(data::NOUNS.lines());
        out.extend(data::NAMES.lines());
        out.extend(data::FORM_TO_LEMMA.iter().map(|&(form, _)| form));
        out.extend(policy::INVARIANT);
        out.extend(policy::SINGULAR_CHOICE.iter().map(|&(k, _)| k));
    }
    out
}

const ALL_POS: [PartOfSpeech; 4] = [
    PartOfSpeech::Noun,
    PartOfSpeech::Verb,
    PartOfSpeech::Adjective,
    PartOfSpeech::Adverb,
];

#[test]
fn lemma_candidates_are_lemmas_of_their_part_of_speech() {
    let mut bad: Vec<String> = Vec::new();
    let mut most = 0;
    for pos in ALL_POS {
        for w in lemma_inputs(pos) {
            let all = crate::lemmas(w);
            most = most.max(all.len());
            for l in crate::lemmas_for(w, pos) {
                if l.pos != pos || !is_lemma_of(l.text, pos) {
                    bad.push(std::format!("{w}: {} is no {pos:?} lemma", l.text));
                }
            }
        }
    }
    assert!(bad.is_empty(), "bad candidates:\n{}", bad.join("\n"));
    assert!(
        most <= crate::pos::LEMMA_CAPACITY - 4,
        "{most} table-derived candidates"
    );
}

#[test]
fn every_lemma_lists_itself_and_lemmatizes_to_itself_when_first() {
    let mut bad: Vec<String> = Vec::new();
    for (pos, words, names, _) in lemma_pos() {
        for w in words.lines().chain(names.lines()) {
            let found = crate::lemmas_for(w, pos);
            if !found.clone().any(|l| l.text == w) {
                bad.push(std::format!("{w} ({pos:?}) does not list itself"));
            } else if found.first().map(|l| l.text) == Some(w) && crate::lemmatize(w, pos) != w {
                bad.push(std::format!("{w} ({pos:?}) lemmatizes away from itself"));
            }
        }
    }
    assert!(bad.is_empty(), "self lemmas:\n{}", bad.join("\n"));
}

#[test]
fn first_noun_candidate_is_singularizes_checked_answer() {
    let mut bad: Vec<String> = Vec::new();
    for w in lemma_inputs(PartOfSpeech::Noun) {
        let want = singularize(w);
        let found = crate::lemmas_for(w, PartOfSpeech::Noun);
        // When singularize's answer is a dictionary lemma it comes first;
        // otherwise (a policy-listed word WordNet lacks, a typo form the
        // policy excludes) it is no candidate at all.
        if is_lemma_of(&want, PartOfSpeech::Noun) {
            let got = found.first().map(|l| l.text);
            if got != Some(&*want) {
                bad.push(std::format!("{w}: {got:?} but singularize gives {want}"));
            }
        } else if found.clone().any(|l| l.text == &*want) {
            bad.push(std::format!("{w}: lists non-lemma {want}"));
        }
        if crate::lemmatize(w, PartOfSpeech::Noun) != want {
            bad.push(std::format!("{w}: lemmatize differs from singularize"));
        }
    }
    assert!(bad.is_empty(), "noun candidates:\n{}", bad.join("\n"));
}

#[test]
fn a_noun_candidate_is_a_dictionary_lemma_not_a_policy_word() {
    use PartOfSpeech::Noun;
    for w in ["ellipses", "chasses", "pooves"] {
        assert!(!is_lemma_of(w, Noun), "{w} is now a WordNet noun");
        assert!(crate::lemmas_for(w, Noun).all(|l| l.text != w), "{w}");
        assert_eq!(crate::lemmatize(w, Noun), singularize(w));
    }
}

#[test]
fn short_and_letterless_lemmas_list_themselves() {
    use PartOfSpeech::*;
    let own = |w: &str, pos| {
        crate::lemmas_for(w, pos)
            .map(|l| l.text)
            .collect::<Vec<_>>()
    };
    assert!(is_lemma_of("a", Noun) && is_lemma_of("10", Adjective));
    assert_eq!(own("a", Noun), ["a"]);
    assert_eq!(own("10", Adjective), ["10"]);
    assert_eq!(crate::lemmatize("10", Adjective), "10");
    assert_eq!(singularize("a"), "a");
    // Not a lemma of that part of speech: nothing; and not one word: nothing.
    assert!(own("10", Verb).is_empty() && own("s", Verb).is_empty());
    assert!(crate::lemmas("").is_empty() && crate::lemmas(" a").is_empty());
}

#[test]
fn capitalised_only_lemmas_are_known_but_never_a_rule_target() {
    use PartOfSpeech::*;
    let first = |w: &str, pos| crate::lemmas_for(w, pos).first();
    let lemma = |text, pos| Some(crate::Lemma { text, pos });
    assert_eq!(first("Americanize", Verb), lemma("americanize", Verb));
    assert_eq!(first("african", Adjective), lemma("african", Adjective));
    assert!(matches!(
        crate::lemmatize("Americanize", Verb),
        Cow::Borrowed(_)
    ));
    assert_eq!(crate::lemmatize("Americanize", Verb), "Americanize");
    assert_eq!(crate::lemmatize("AFRICAN", Adjective), "AFRICAN");
    // The word is known, so it is not a lemma of a lower-case rule stem: the
    // plural "africans" has no adjective reading through "african".
    for (names, pos) in [
        (data::VERB_NAMES, Verb),
        (data::ADJECTIVE_NAMES, Adjective),
        (data::ADVERB_NAMES, Adverb),
    ] {
        for w in names.lines() {
            for suffix in ["s", "es", "ed", "ing", "er", "est"] {
                let longer = std::format!("{w}{suffix}");
                assert!(
                    crate::lemmas_for(&longer, pos).all(|l| l.text != w),
                    "{longer} reaches {w}"
                );
            }
        }
    }
}

#[test]
fn lemma_tables_are_well_formed() {
    for (pos, words, names, forms) in lemma_pos() {
        well_formed_lines(words);
        well_formed_lines(names);
        for w in names.lines() {
            assert!(
                !contains(words, w),
                "{w} is both a lemma and capitalised-only"
            );
        }
        assert!(is_strictly_sorted(forms), "{pos:?} forms unsorted");
        for &(form, lemma) in forms {
            assert!(
                contains(words, lemma) || contains(names, lemma),
                "{form} -> {lemma} is no {pos:?}"
            );
            assert!(
                form == form.to_lowercase() && form.trim() == form && !form.is_empty(),
                "{form:?}"
            );
        }
    }
    let keys: Vec<(&str, PartOfSpeech)> = policy::LEMMA_CHOICE.iter().map(|r| (r.0, r.1)).collect();
    assert!(is_strictly_sorted(&keys), "LEMMA_CHOICE unsorted");
    for &(form, pos, lemma) in policy::LEMMA_CHOICE {
        assert!(
            pos != PartOfSpeech::Noun && is_lemma_of(lemma, pos),
            "{form}"
        );
    }
    assert!(is_strictly_sorted(policy::LEMMA_EXCLUDED));
    for &(form, pos, lemma) in policy::LEMMA_EXCLUDED {
        assert!(pos != PartOfSpeech::Noun, "{form}");
        let table = lemma_pos().iter().find(|r| r.0 == pos).map(|r| r.3);
        let listed = table.is_some_and(|t| t.contains(&(form, lemma)));
        assert!(!listed, "{form} -> {lemma} is excluded but listed");
    }
}

#[test]
fn others_words_offer_only_nouns_they_are_the_plural_of() {
    use PartOfSpeech::Noun;
    let mut with_reading = 0;
    for w in data::OTHERS.lines() {
        for l in crate::lemmas_for(w, Noun) {
            with_reading += 1;
            // The same gate as singularize: the word is not a noun, so a
            // noun reading must be one whose plural the word is.
            assert_eq!(
                crate::resolve::plural(l.text).0,
                w,
                "{w}: noun candidate {} is not a noun it is the plural of",
                l.text
            );
            assert_eq!(singularize(w), l.text, "{w}");
        }
    }
    assert!(with_reading > 0, "no OTHERS word has a noun reading");
}

/// Whether the suffix rules lead from `form` back to the verb `lemma`.
fn is_rule_spelling(form: &str, lemma: &str) -> bool {
    let mut hit = false;
    crate::rules::verb_stems(form, &mut |stem| hit |= stem == lemma);
    hit
}

#[test]
fn verb_tables_are_well_formed() {
    let parts: Vec<(&str, &str)> = policy::VERB_PARTS.iter().map(|r| (r.0, r.1)).collect();
    assert!(is_strictly_sorted(&parts), "VERB_PARTS unsorted");
    let extra: Vec<(&str, &str)> = policy::VERB_EXTRA_FORMS
        .iter()
        .map(|r| (r.0, r.1))
        .collect();
    assert!(is_strictly_sorted(&extra), "VERB_EXTRA_FORMS unsorted");
    let is_form = |form: &str, lemma: &str| data::VERB_FORMS.contains(&(form, lemma));
    for &(lemma, form, forms) in policy::VERB_PARTS {
        assert!(contains(data::VERBS, lemma), "{lemma} is no verb");
        assert!(!forms.is_empty(), "{lemma} {form}");
        assert!(
            form == lemma || is_form(form, lemma) || is_rule_spelling(form, lemma),
            "VERB_PARTS {lemma} {form}: neither the lemma, a WordNet form nor a rule spelling"
        );
    }
    for &(form, lemma, forms) in policy::VERB_EXTRA_FORMS {
        assert!(contains(data::VERBS, lemma), "{lemma} is no verb");
        assert!(!forms.is_empty(), "{form} {lemma}");
        assert!(
            form != lemma && !is_form(form, lemma) && !is_rule_spelling(form, lemma),
            "VERB_EXTRA_FORMS {form} {lemma}: belongs in VERB_PARTS"
        );
        assert!(!parts.contains(&(lemma, form)), "{form} {lemma} in both");
    }
}

#[test]
fn every_verb_table_row_reads_back_exactly() {
    let parts = policy::VERB_PARTS
        .iter()
        .map(|&(l, f, forms)| (l, f, forms));
    let extra = policy::VERB_EXTRA_FORMS
        .iter()
        .map(|&(f, l, forms)| (l, f, forms));
    for (lemma, form, forms) in parts.chain(extra) {
        let found = crate::verb_readings(form).find(|r| r.lemma == lemma);
        assert_eq!(
            found.map(|r| r.forms),
            Some(forms),
            "{form} as a form of {lemma}"
        );
    }
}

#[test]
fn third_person_check_matches_the_built_form() {
    // `verb_readings` compares with `Inflector::is_third_person_of`, which
    // must agree with `third_person_singular` without building the form.
    let inflector = crate::Inflector::new();
    let mut checked = 0;
    for verb in crate::data::VERBS.lines().filter(|v| !v.is_empty()) {
        let built = inflector.third_person_singular(verb);
        assert!(
            inflector.is_third_person_of(verb, &built) || built == verb,
            "{verb} -> {built}"
        );
        for wrong in [std::format!("{verb}s"), std::format!("{verb}es")] {
            if wrong != built {
                assert!(
                    !inflector.is_third_person_of(verb, &wrong),
                    "{verb} -> {wrong}"
                );
            }
        }
        checked += 1;
    }
    assert!(checked > 8000);
}

/// Whether `word` reads back through `verb_readings` as a `form` of `lemma`.
fn reads_as(word: &str, lemma: &str, form: crate::VerbForm) -> bool {
    crate::verb_readings(word).any(|r| r.lemma == lemma && r.forms.contains(form))
}

#[test]
fn past_round_trip_holds_for_every_verb() {
    use crate::VerbForm::{Past, PastParticiple};
    let mut failures: Vec<String> = Vec::new();
    let mut checked = 0;
    for v in data::VERBS.lines() {
        if v.is_empty()
            || v.chars().any(char::is_whitespace)
            || policy::MODALS.contains(&v)
            || policy::PAST_DEFECTIVE.contains(&v)
            // "o.d.", "wildin'": not a word ending, so left unchanged.
            || !v.ends_with(char::is_alphanumeric)
        {
            continue;
        }
        checked += 1;
        let past = crate::past_tense(v);
        if !reads_as(&past, v, Past) {
            failures.push(std::format!("past_tense({v}) = {past}"));
        }
        let part = crate::past_participle(v);
        if !reads_as(&part, v, PastParticiple) {
            failures.push(std::format!("past_participle({v}) = {part}"));
        }
        for form in crate::past_tense_forms(v) {
            if !reads_as(&form, v, Past) {
                failures.push(std::format!("past_tense_forms({v}) item {form}"));
            }
        }
        for form in crate::past_participle_forms(v) {
            if !reads_as(&form, v, PastParticiple) {
                failures.push(std::format!("past_participle_forms({v}) item {form}"));
            }
        }
    }
    std::println!("past round trip: {checked} lemmas checked");
    std::println!("{} failures", failures.len());
    for f in failures.iter().take(50) {
        std::println!("{f}");
    }
    assert!(
        failures.is_empty(),
        "{} round-trip failures",
        failures.len()
    );
    assert!(checked > 8_600, "{checked}");
}

#[test]
fn past_agrees_with_wordnet_doubling() {
    let mut checked = 0;
    for v in data::VERBS.lines() {
        let Some(last) = v.chars().last() else {
            continue;
        };
        let consonant = last.is_ascii_lowercase() && !"aeiouwxy".contains(last);
        let has_rows = policy::VERB_PARTS.iter().any(|r| r.0 == v)
            || policy::VERB_EXTRA_FORMS.iter().any(|r| r.1 == v);
        let chosen = policy::PAST_CHOICE.binary_search_by(|r| r.0.cmp(v)).is_ok();
        if !consonant || has_rows || chosen {
            continue;
        }
        let doubled = if last == 'c' {
            std::format!("{v}ked")
        } else {
            std::format!("{v}{last}ed")
        };
        let listed = data::VERB_FORMS
            .binary_search_by(|&(f, l)| (f, l).cmp(&(doubled.as_str(), v)))
            .is_ok();
        if !listed {
            continue;
        }
        let single =
            policy::PAST_SINGLE.contains(&v) || (last == 'l' && !policy::PAST_DOUBLE.contains(&v));
        let want = if single {
            crate::rules::regular_past(v, false)
        } else {
            doubled
        };
        assert_eq!(crate::past_tense(v), want, "{v}");
        checked += 1;
    }
    std::println!("past doubling: {checked} lemmas checked");
    assert!(checked > 0);
}

#[test]
fn past_forms_list_canonical_first() {
    for v in ["take", "hang", "cancel", "travel", "dream", "cut"] {
        let past: Vec<_> = crate::past_tense_forms(v).collect();
        assert_eq!(past.first(), Some(&crate::past_tense(v)), "{v}");
        let part: Vec<_> = crate::past_participle_forms(v).collect();
        assert_eq!(part.first(), Some(&crate::past_participle(v)), "{v}");
        for list in [past, part] {
            let mut sorted = list.clone();
            sorted.sort();
            sorted.dedup();
            assert_eq!(sorted.len(), list.len(), "{v}: {list:?}");
        }
    }
}

#[test]
fn past_forms_leave_room_for_an_override() {
    // An override adds at most one form ahead of the table-derived ones.
    let room = crate::inflected_forms::FORMS_CAPACITY - 1;
    let mut max = (0, "");
    for v in data::VERBS.lines().chain(data::VERB_NAMES.lines()) {
        for count in [
            crate::past_tense_forms(v).count(),
            crate::past_participle_forms(v).count(),
        ] {
            if count > max.0 {
                max = (count, v);
            }
        }
    }
    std::println!("past forms: max count {} ({})", max.0, max.1);
    assert!(max.0 <= room, "{} has {} forms", max.1, max.0);
}

/// The sense tables: their shape, and that the index, the synsets, the
/// glosses and the relations agree with one another and with the public
/// lookup.
#[cfg(feature = "senses")]
mod sense_tables {
    extern crate std;

    use alloc::vec::Vec;
    use std::string::{String, ToString};

    use crate::case::Lower;
    use crate::lookup::value;
    use crate::{data, sense, senses, senses_for, PartOfSpeech, Relation, SynsetId};

    /// The `(key, value)` rows of a sense table, checking the shape of every
    /// line on the way: one tab, a key and a value, keys sorted and unique.
    fn rows(name: &str, table: &'static str) -> Vec<(&'static str, &'static str)> {
        assert!(table.ends_with('\n'), "{name} does not end with a newline");
        let rows: Vec<(&str, &str)> = table
            .strip_suffix('\n')
            .unwrap_or(table)
            .split('\n')
            .map(|line| {
                assert_eq!(line.matches('\t').count(), 1, "{name}: {line:?}");
                let (key, value) = line.split_once('\t').unwrap();
                assert!(!key.is_empty() && !value.is_empty(), "{name}: {line:?}");
                (key, value)
            })
            .collect();
        for pair in rows.windows(2) {
            assert!(
                pair[0].0.as_bytes() < pair[1].0.as_bytes(),
                "{name}: {:?} is not before {:?}",
                pair[0].0,
                pair[1].0
            );
        }
        rows
    }

    /// The id a table writes as `key`.
    fn id(key: &str) -> SynsetId {
        let parsed = std::format!("oewn-{key}").parse::<SynsetId>();
        parsed.unwrap_or_else(|_| panic!("{key:?} is not a synset id"))
    }

    #[test]
    fn sense_tables_are_well_formed() {
        let index = rows("SENSE_INDEX", data::SENSE_INDEX);
        let synsets = rows("SYNSETS", data::SYNSETS);
        let glosses = rows("GLOSSES", data::GLOSSES);
        assert!(!index.is_empty() && !synsets.is_empty());
        // The same synsets, in the same order, in both tables.
        assert_eq!(synsets.len(), glosses.len());
        assert!(synsets.iter().zip(&glosses).all(|(s, g)| s.0 == g.0));
        for &(key, members) in &synsets {
            id(key);
            let members: Vec<&str> = members.split('|').collect();
            for (i, member) in members.iter().enumerate() {
                assert!(!member.is_empty(), "{key}: an empty member");
                assert!(!members[..i].contains(member), "{key}: {member} twice");
            }
        }
        for &(lemma, _) in &index {
            // A key is what a lookup of it searches for.
            assert_eq!(Lower::new(lemma).as_str(), lemma, "{lemma:?}");
        }
    }

    #[test]
    fn every_index_line_lists_synsets_of_its_lemma() {
        let order = |pos: PartOfSpeech| match pos {
            PartOfSpeech::Noun => 0,
            PartOfSpeech::Verb => 1,
            PartOfSpeech::Adjective => 2,
            PartOfSpeech::Adverb => 3,
        };
        let mut bad: Vec<String> = Vec::new();
        for (lemma, ids) in rows("SENSE_INDEX", data::SENSE_INDEX) {
            let keys: Vec<&str> = ids.split(' ').collect();
            let mut last = 0;
            for (i, key) in keys.iter().enumerate() {
                let id = id(key);
                if keys[..i].contains(key) {
                    bad.push(std::format!("{lemma}: {key} twice"));
                }
                // Nouns, then verbs, adjectives and adverbs.
                if order(id.part_of_speech()) < last {
                    bad.push(std::format!("{lemma}: {key} out of order"));
                }
                last = order(id.part_of_speech());
                // The synset exists and has the lemma among its members.
                match sense(id) {
                    Some(found) => {
                        if !found.members().any(|m| m.to_lowercase() == lemma) {
                            bad.push(std::format!("{lemma}: not a member of {key}"));
                        }
                    }
                    None => bad.push(std::format!("{lemma}: {key} is not a synset")),
                }
            }
            // The public lookup yields every id of the line, in order.
            let found: Vec<String> = senses(lemma).map(|s| s.id().to_string()).collect();
            if !found
                .iter()
                .map(|id| &id["oewn-".len()..])
                .eq(keys.iter().copied())
            {
                bad.push(std::format!("{lemma}: senses() gives {found:?}"));
            }
            // Each part of speech gives its own senses and no others, and
            // the four together are the whole line in its order.
            let mut by_pos: Vec<String> = Vec::new();
            for pos in [
                PartOfSpeech::Noun,
                PartOfSpeech::Verb,
                PartOfSpeech::Adjective,
                PartOfSpeech::Adverb,
            ] {
                for found in senses_for(lemma, pos) {
                    if found.part_of_speech() != pos {
                        bad.push(std::format!("{lemma}: {} for {pos:?}", found.id()));
                    }
                    by_pos.push(found.id().to_string());
                }
            }
            if by_pos != found {
                bad.push(std::format!("{lemma}: senses_for() gives {by_pos:?}"));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn every_member_is_indexed_under_its_synset() {
        let mut bad: Vec<String> = Vec::new();
        for (key, members) in rows("SYNSETS", data::SYNSETS) {
            for member in members.split('|') {
                let listed = value(data::SENSE_INDEX, &member.to_lowercase())
                    .is_some_and(|ids| ids.split(' ').any(|id| id == key));
                // The same through the public lookup, in the member's own case.
                let found = senses(member).any(|s| s.id() == id(key));
                if !listed || !found {
                    bad.push(std::format!("{key}: {member}"));
                }
            }
        }
        assert!(
            bad.is_empty(),
            "members that do not lead back to their synset:\n{}",
            bad.join("\n")
        );
    }

    #[test]
    fn every_synset_resolves_from_its_id() {
        let synsets = rows("SYNSETS", data::SYNSETS);
        let glosses = rows("GLOSSES", data::GLOSSES);
        for (&(key, members), &(_, gloss)) in synsets.iter().zip(&glosses) {
            let id = id(key);
            assert_eq!(id.to_string(), std::format!("oewn-{key}"));
            assert_eq!(id.to_string().parse(), Ok(id));
            let found = sense(id).unwrap_or_else(|| panic!("{key} does not resolve"));
            assert_eq!(found.id(), id);
            assert_eq!(found.part_of_speech(), id.part_of_speech());
            assert!(found.members().eq(members.split('|')), "{key}");
            assert_eq!(found.gloss(), gloss, "{key}");
        }
    }

    /// The relation a link's symbol stands for, its place in the order of a
    /// line, and the symbol of the link that mirrors it.
    fn kind(symbol: &str) -> Option<(Relation, u8, &'static str)> {
        match symbol {
            "&" => Some((Relation::Similar, 0, "&")),
            "@" => Some((Relation::Hypernym, 1, "~")),
            "~" => Some((Relation::Hyponym, 2, "@")),
            "^" => Some((Relation::AlsoSee, 3, "^")),
            _ => None,
        }
    }

    #[test]
    fn every_relation_line_gives_the_related_senses() {
        let relations = rows("SENSE_RELATIONS", data::SENSE_RELATIONS);
        assert!(!relations.is_empty());
        let mut bad: Vec<String> = Vec::new();
        for &(key, line) in &relations {
            let from = sense(id(key)).unwrap_or_else(|| panic!("{key} is not a synset"));
            let links: Vec<&str> = line.split(' ').collect();
            let mut want = Vec::new();
            let mut last = 0;
            for (i, link) in links.iter().enumerate() {
                // A symbol, then the id of another synset.
                let (symbol, target) = link.split_at(1);
                let Some((relation, rank, mirror)) = kind(symbol) else {
                    bad.push(std::format!("{key}: unknown symbol in {link:?}"));
                    continue;
                };
                let Some(to) = sense(id(target)) else {
                    bad.push(std::format!("{key}: {target} is not a synset"));
                    continue;
                };
                if target == key {
                    bad.push(std::format!("{key}: related to itself"));
                }
                if links[..i].contains(link) {
                    bad.push(std::format!("{key}: {link} twice"));
                }
                // Similar, then hypernym, hyponym and also-see.
                if rank < last {
                    bad.push(std::format!("{key}: {link} out of order"));
                }
                last = rank;
                // The target's own line holds the link back.
                let back = std::format!("{mirror}{key}");
                let mirrored = value(data::SENSE_RELATIONS, target)
                    .is_some_and(|line| line.split(' ').any(|link| link == back));
                if !mirrored {
                    bad.push(std::format!("{key}: {link} has no {back} in return"));
                }
                want.push((relation, to));
            }
            // The public lookup yields every link of the line, in order.
            let related = from.related();
            if related.size_hint() != (0, Some(links.len())) {
                bad.push(std::format!("{key}: size_hint {:?}", related.size_hint()));
            }
            let found: Vec<_> = related.map(|r| (r.relation, r.sense)).collect();
            if found != want {
                bad.push(std::format!("{key}: related() gives {found:?}"));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn a_synset_without_a_relation_line_has_no_related_senses() {
        let mut without = 0;
        for (key, _) in rows("SYNSETS", data::SYNSETS) {
            if value(data::SENSE_RELATIONS, key).is_none() {
                without += 1;
                let from = sense(id(key)).unwrap();
                assert!(from.related().next().is_none(), "{key}");
                assert_eq!(from.related().size_hint(), (0, Some(0)), "{key}");
            }
        }
        // Some synsets stand alone, and most do not.
        let all = rows("SYNSETS", data::SYNSETS).len();
        assert!(0 < without && without < all / 2, "{without} of {all}");
    }
}
