//! Verb readings through the public API only: the lemma and forms of a verb
//! spelling, their order, the policy-added forms, case, and robustness.

use moult::PartOfSpeech::Verb;
use moult::VerbForm::{self, *};
use moult::{Inflector, VerbForms};

fn readings(inflector: &Inflector, word: &str) -> Vec<(String, Vec<VerbForm>)> {
    inflector
        .verb_readings(word)
        .map(|r| (r.lemma.to_string(), r.forms.iter().collect()))
        .collect()
}

/// A lemma and its forms, in declaration order.
type Reading = (&'static str, &'static [VerbForm]);

fn owned(want: &[Reading]) -> Vec<(String, Vec<VerbForm>)> {
    want.iter()
        .map(|&(lemma, forms)| (lemma.to_string(), forms.to_vec()))
        .collect()
}

/// `(word, readings)`: each reading is a lemma and its forms in declaration
/// order, in the order of the word's verb candidates.
const CASES: &[(&str, &[Reading])] = &[
    // The issue's examples.
    ("shown", &[("show", &[PastParticiple])]),
    ("took", &[("take", &[Past])]),
    ("walked", &[("walk", &[Past, PastParticiple])]),
    ("cut", &[("cut", &[Base, Present, Past, PastParticiple])]),
    ("saw", &[("see", &[Past]), ("saw", &[Base, Present])]),
    // A lemma with past rows has no regular -ed reading.
    ("taked", &[]),
    ("overeated", &[]),
    // A form WordNet does not list, added by policy.
    ("overate", &[("overeat", &[Past])]),
    ("overeaten", &[("overeat", &[PastParticiple])]),
    // Review round 1: regular forms beside irregular or zero-change ones,
    // and the -s forms of the lexical verbs can and will (the modals take none).
    ("costed", &[("cost", &[Past, PastParticiple])]),
    ("slayed", &[("slay", &[Past, PastParticiple])]),
    ("cans", &[("can", &[ThirdPersonSingular])]),
    ("wills", &[("will", &[ThirdPersonSingular])]),
    // Review round 2: compounds of irregular verbs; the listed forms also
    // block the regular -ed spelling.
    ("unsaw", &[("unsee", &[Past])]),
    ("unseen", &[("unsee", &[PastParticiple])]),
    ("unseed", &[]),
    ("stock-took", &[("stock-take", &[Past])]),
    ("stock-taken", &[("stock-take", &[PastParticiple])]),
    ("stock-taked", &[]),
    (
        "counterstruck",
        &[("counterstrike", &[Past, PastParticiple])],
    ),
    ("counterstriked", &[]),
    // The be family.
    ("be", &[("be", &[Base])]),
    ("am", &[("be", &[Present])]),
    ("are", &[("be", &[Present])]),
    ("is", &[("be", &[ThirdPersonSingular])]),
    ("was", &[("be", &[Past])]),
    ("were", &[("be", &[Past])]),
    ("been", &[("be", &[PastParticiple])]),
    ("being", &[("be", &[PresentParticiple])]),
    // Shape rules.
    ("walks", &[("walk", &[ThirdPersonSingular])]),
    ("walking", &[("walk", &[PresentParticiple])]),
    // lay and lie; lie (tell a lie) is regular.
    ("lay", &[("lay", &[Base, Present]), ("lie", &[Past])]),
    ("lain", &[("lie", &[PastParticiple])]),
    ("lied", &[("lie", &[Past, PastParticiple])]),
    ("showed", &[("show", &[Past, PastParticiple])]),
    // A past that is a lemma too: the order is lemmas_for's.
    (
        "found",
        &[
            ("find", &[Past, PastParticiple]),
            ("found", &[Base, Present]),
        ],
    ),
    (
        "ground",
        &[
            ("grind", &[Past, PastParticiple]),
            ("ground", &[Base, Present]),
        ],
    ),
    (
        "bound",
        &[
            ("bind", &[Past, PastParticiple]),
            ("bound", &[Base, Present]),
        ],
    ),
    (
        "wound",
        &[
            ("wind", &[Past, PastParticiple]),
            ("wound", &[Base, Present]),
        ],
    ),
    ("bore", &[("bear", &[Past]), ("bore", &[Base, Present])]),
    ("laid", &[("lay", &[Past, PastParticiple])]),
    // Mixed verbs list their regular forms too.
    ("hung", &[("hang", &[Past, PastParticiple])]),
    ("hanged", &[("hang", &[Past, PastParticiple])]),
    ("learnt", &[("learn", &[Past, PastParticiple])]),
    ("learned", &[("learn", &[Past, PastParticiple])]),
    ("got", &[("get", &[Past, PastParticiple])]),
    ("gotten", &[("get", &[PastParticiple])]),
    ("born", &[("bear", &[PastParticiple])]),
    ("borne", &[("bear", &[PastParticiple])]),
    // Zero-change verbs, and those whose base is also a participle.
    ("read", &[("read", &[Base, Present, Past, PastParticiple])]),
    ("let", &[("let", &[Base, Present, Past, PastParticiple])]),
    ("quit", &[("quit", &[Base, Present, Past, PastParticiple])]),
    ("quitted", &[("quit", &[Past, PastParticiple])]),
    ("come", &[("come", &[Base, Present, PastParticiple])]),
    ("came", &[("come", &[Past])]),
    ("run", &[("run", &[Base, Present, PastParticiple])]),
    ("ran", &[("run", &[Past])]),
    ("beat", &[("beat", &[Base, Present, Past, PastParticiple])]),
    ("beaten", &[("beat", &[PastParticiple])]),
    ("browbeat", &[("browbeat", &[Base, Present, Past])]),
    // Policy-added forms; struck is WordNet's.
    ("stricken", &[("strike", &[PastParticiple])]),
    ("struck", &[("strike", &[Past, PastParticiple])]),
    (
        "rebound",
        &[
            ("rebound", &[Base, Present]),
            ("rebind", &[Past, PastParticiple]),
        ],
    ),
    // Spelling variants.
    ("co-ordinate", &[("coordinate", &[Base, Present])]),
    ("co-ordinates", &[("coordinate", &[ThirdPersonSingular])]),
    ("co-ordinated", &[("coordinate", &[Past, PastParticiple])]),
    (
        "chevies",
        &[
            ("chivy", &[ThirdPersonSingular]),
            ("chevy", &[ThirdPersonSingular]),
        ],
    ),
    // A lone irregular -ed row still blocks the regular spelling.
    ("bled", &[("bleed", &[Past, PastParticiple])]),
    ("bleeded", &[]),
    ("buyed", &[]),
    // Case is ignored; lemmas are lower case.
    ("Shown", &[("show", &[PastParticiple])]),
    ("SHOWN", &[("show", &[PastParticiple])]),
    // Not one word, or no verb candidate.
    ("is it", &[]),
    ("", &[]),
    ("qwzx", &[]),
];

#[test]
fn readings_of_the_acceptance_table() {
    let inflector = Inflector::new();
    let mut bad = Vec::new();
    for &(word, want) in CASES {
        let got = readings(&inflector, word);
        if got != owned(want) {
            bad.push(format!("{word:?}: got {got:?}, want {want:?}"));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

#[test]
fn readings_follow_the_order_of_lemmas_for() {
    for word in [
        "saw", "lay", "found", "ground", "bore", "rebound", "bode", "chevies",
    ] {
        let lemmas: Vec<&str> = moult::lemmas_for(word, Verb).map(|l| l.text).collect();
        let lemmas_of_readings: Vec<&str> = moult::verb_readings(word).map(|r| r.lemma).collect();
        assert_eq!(lemmas_of_readings, lemmas, "{word}");
    }
}

#[test]
fn lemmas_for_finds_policy_added_forms() {
    for word in ["overate", "overeaten", "Overate"] {
        let lemmas: Vec<&str> = moult::lemmas_for(word, Verb).map(|l| l.text).collect();
        assert_eq!(lemmas, ["overeat"], "{word}");
        assert_eq!(
            moult::lemmatize(word, Verb).to_lowercase(),
            "overeat",
            "{word}"
        );
    }
}

#[test]
fn readings_iterator_is_exact_size() {
    let mut all = moult::verb_readings("saw");
    assert_eq!(all.len(), 2);
    assert_eq!(all.size_hint(), (2, Some(2)));
    assert_eq!(all.first().map(|r| r.lemma), Some("see"));
    assert_eq!(all.next().map(|r| r.lemma), Some("see"));
    assert_eq!(all.len(), 1);
    assert_eq!(all.first().map(|r| r.lemma), Some("saw"));
    assert!(all.next().is_some());
    assert!(all.is_empty() && all.next().is_none() && all.first().is_none());
}

#[test]
fn free_function_matches_a_default_inflector() {
    let new = Inflector::new();
    let default = Inflector::default();
    for &(word, _) in CASES {
        for inf in [&new, &default] {
            assert!(
                inf.verb_readings(word).eq(moult::verb_readings(word)),
                "{word}"
            );
        }
    }
}

#[test]
fn a_third_person_override_gives_its_reading() {
    let inflector = Inflector::builder()
        .third_person_singular("can", "cans")
        .third_person_singular("walk", "walkx")
        .build()
        .unwrap();
    assert_eq!(
        readings(&inflector, "cans"),
        owned(&[("can", &[ThirdPersonSingular])])
    );
    assert_eq!(
        readings(&inflector, "walkx"),
        owned(&[("walk", &[ThirdPersonSingular])])
    );
    // The override replaces the rule form.
    assert!(readings(&inflector, "walks").is_empty());
    // The default inflector reads "cans" as the lexical can's third person
    // singular too (a listed row), although `third_person_singular("can")`
    // leaves the modal unchanged.
    assert_eq!(
        readings(&Inflector::new(), "cans"),
        owned(&[("can", &[ThirdPersonSingular])])
    );
    assert_eq!(moult::third_person_singular("can"), "can");
}

#[test]
fn verb_forms_set_operations() {
    let forms = VerbForms::PAST | VerbForms::PAST_PARTICIPLE;
    assert_eq!(forms.len(), 2);
    assert!(forms.contains(Past) && forms.contains(PastParticiple));
    assert!(!forms.contains(Base));
    assert_eq!(forms, VerbForms::from(Past).union(PastParticiple.into()));
    assert!(VerbForms::empty().is_empty());
    assert_eq!(format!("{forms:?}"), "{Past, PastParticiple}");
}

struct Xorshift(u64);
impl Xorshift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

#[test]
fn random_strings_never_panic_and_readings_follow_lemmas_for() {
    let alphabet: Vec<char> =
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-' \u{e9}\u{df}\u{130}\u{1F600}"
            .chars()
            .collect();
    let tails = ["s", "es", "ies", "ied", "ing", "ed", "en", "ying", "n"];
    let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15);
    for i in 0..20_000 {
        let len = (rng.next() % 12) as usize;
        let mut w: String = (0..len)
            .map(|_| alphabet[(rng.next() % alphabet.len() as u64) as usize])
            .collect();
        if i % 3 == 0 {
            w.push_str(tails[(rng.next() % tails.len() as u64) as usize]);
        }
        let lemmas: Vec<&str> = moult::lemmas_for(&w, Verb).map(|l| l.text).collect();
        let mut rest = lemmas.iter();
        for r in moult::verb_readings(&w) {
            assert!(
                r.lemma.chars().all(|c| !c.is_uppercase()),
                "{w:?} -> {:?}",
                r.lemma
            );
            assert!(!r.forms.is_empty(), "{w:?} -> {:?}", r.lemma);
            // Every lemma is a candidate, in the same relative order.
            assert!(
                rest.any(|l| *l == r.lemma),
                "{w:?}: {:?} out of order in {lemmas:?}",
                r.lemma
            );
        }
    }
}

#[test]
fn guess_unknown_never_adds_a_reading() {
    // An override lemma that is no WordNet verb: with guessing on,
    // `third_person_singular` would guess "blorps", but a reading is never
    // guessed, so the setting changes nothing here.
    let build = |guess| {
        Inflector::builder()
            .lemma("blorps", Verb, "blorp")
            .guess_unknown(guess)
            .build()
            .unwrap()
    };
    assert_eq!(build(true).third_person_singular("blorp"), "blorps");
    for guess in [false, true] {
        assert!(
            readings(&build(guess), "blorps").is_empty(),
            "guess {guess}"
        );
    }
}

#[test]
fn a_derived_prefix_irregular_past_reads_as_its_lemma() {
    assert_eq!(
        readings(&Inflector::new(), "undergrew"),
        owned(&[("undergrow", &[Past])])
    );
}
