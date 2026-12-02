//! The opt-in fallback: `Inflector::builder().guess_unknown(true)`. The
//! default mode, which never guesses, is tested in tests/cases.rs.

use moult::Inflector;

fn guessing() -> Inflector {
    Inflector::builder().guess_unknown(true).build().unwrap()
}

#[test]
fn guesses_regular_plurals_of_unknown_words() {
    let g = guessing();
    for (input, want) in [
        ("microservices", "microservice"),
        ("namespaces", "namespace"),
        ("webhooks", "webhook"),
        // Resolved by dictionary-checked rules, with or without the guess.
        ("endpoints", "endpoint"),
        ("workflows", "workflow"),
        ("widgets", "widget"),
    ] {
        assert_eq!(g.singularize(input), want, "{input}");
    }
    // Case is kept.
    assert_eq!(guessing().singularize("Microservices"), "Microservices");
}

#[test]
fn still_refuses_what_the_default_refuses() {
    let g = guessing();
    for w in [
        "backwards",
        "afterwards",
        "themselves",
        "superspecies",
        "subseries",
        "facies",
        "biomechanics",
        "tholos",
        "xyrichthys",
        "agaricales",
        "moses",
        "ulysses",
        "kubernetes",
        "Kubernetes",
        "laches",
        "abies",
        "colluvies",
        "hirsuties",
        "natchitoches",
        "lichenes",
        "albanenses",
        "elaps",
        "custodes",
        "perhaps",
        "sometimes",
        "alas",
    ] {
        assert_eq!(g.singularize(w), w, "{w}");
    }
}

/// Known residual of the opt-in fallback, not a goal: a compound whose last
/// part is a noun passes the known-head check although the compound is not a
/// plural. The default mode leaves both words unchanged (tests/cases.rs).
#[test]
fn known_residual_non_word_compounds() {
    let g = guessing();
    assert_eq!(g.singularize("afterhours"), "afterhour");
    assert_eq!(g.singularize("belowstairs"), "belowstair");
}

#[test]
fn acronym_plurals_need_no_guess() {
    for inflector in [Inflector::new(), guessing()] {
        assert_eq!(inflector.singularize("IDs"), "ID");
        assert_eq!(inflector.singularize("OSes"), "OS");
    }
}

#[test]
fn default_builder_does_not_guess() {
    let plain = Inflector::builder().build().unwrap();
    assert_eq!(plain.singularize("microservices"), "microservices");
    assert_eq!(
        Inflector::default().singularize("microservices"),
        "microservices"
    );
    let off = Inflector::builder()
        .guess_unknown(true)
        .guess_unknown(false)
        .build()
        .unwrap();
    assert_eq!(off.singularize("microservices"), "microservices");
}

#[test]
fn is_noun_ignores_the_flag() {
    let g = guessing();
    for w in [
        "microservices",
        "waves",
        "gas",
        "mice",
        "blorps",
        "perhaps",
        "IDs",
    ] {
        assert_eq!(g.is_noun(w), moult::is_noun(w), "{w}");
    }
}

/// Pluralize must not depend on the flag, including for unknown words.
#[test]
fn pluralize_is_identical_in_both_modes() {
    let g = guessing();
    let plain = Inflector::new();
    let mut words: Vec<String> = Vec::new();
    // Every PLURAL input of the acceptance table.
    let cases = include_str!("cases.rs");
    let plural = cases.split("const PLURAL").nth(1).unwrap();
    let plural = plural.split("fn check").next().unwrap();
    for line in plural.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("(\"") {
            words.push(rest.split('"').next().unwrap().to_string());
        }
    }
    assert!(words.len() > 50);
    // Unknown words, plural-looking and not, and compounds.
    for w in [
        "microservices",
        "microservice",
        "namespaces",
        "webhooks",
        "afterhours",
        "belowstairs",
        "blorps",
        "blorp",
        "zorbit",
        "zorbits",
        "kubernetes",
        "moses",
        "ulysses",
        "laches",
        "elaps",
        "facies",
        "tholos",
        "backwards",
        "Foobars",
        "FOOBARS",
        "IDs",
        "SKUs",
        "quuxes",
        "frobnicate",
        "frobnicates",
        "xyz",
        "wibbleies",
        "wibbley",
    ] {
        words.push(w.to_string());
    }
    // A few hundred dictionary words, spread across the noun list.
    let nouns = include_str!("../src/nouns.txt");
    words.extend(nouns.lines().step_by(150).map(str::to_string));
    // Unknown words made from them.
    let extra: Vec<String> = words
        .iter()
        .flat_map(|w| [format!("{w}zq"), format!("{w}zqs"), format!("un{w}s")])
        .collect();
    words.extend(extra);
    assert!(words.len() > 300);
    for w in &words {
        assert_eq!(g.pluralize(w), plain.pluralize(w), "pluralize({w})");
    }
}

#[test]
fn third_person_does_not_guess_by_default() {
    use std::borrow::Cow;
    let plain = Inflector::builder().build().unwrap();
    let default = Inflector::default();
    for w in ["upsert", "onboard", "dockerize"] {
        for got in [
            moult::third_person_singular(w),
            plain.third_person_singular(w),
            default.third_person_singular(w),
        ] {
            assert!(matches!(got, Cow::Borrowed(s) if s == w), "{w}");
        }
    }
}

#[test]
fn guesses_third_person_of_unknown_verbs() {
    let g = guessing();
    for (input, want) in [
        ("upsert", "upserts"),
        ("onboard", "onboards"),
        ("dockerize", "dockerizes"),
        // Guessed -o verbs always take -s.
        ("flurbo", "flurbos"),
        ("glorch", "glorches"),
        ("blorpy", "blorpies"),
    ] {
        assert_eq!(g.third_person_singular(input), want, "{input}");
    }
}

#[test]
fn third_person_guess_refuses_forms_and_non_lower_case_words() {
    use std::borrow::Cow;
    let g = guessing();
    for w in [
        // Forms of a known verb have lemma candidates.
        "lives",
        "lived",
        "living",
        // Unknown forms are refused by their endings.
        "upserts",
        "upserted",
        "upserting",
        // Capitalised, non-letter and short inputs are refused.
        "Upsert",
        "ups3rt",
        "abc",
    ] {
        assert!(
            matches!(g.third_person_singular(w), Cow::Borrowed(s) if s == w),
            "{w}"
        );
    }
}

#[test]
fn third_person_guess_never_changes_a_known_verbs_answer() {
    let g = guessing();
    let plain = Inflector::new();
    let verbs = include_str!("../src/verbs.txt");
    let names = include_str!("../src/verb_names.txt");
    for w in verbs.lines().chain(names.lines()) {
        assert_eq!(
            g.third_person_singular(w),
            plain.third_person_singular(w),
            "{w}"
        );
    }
}

#[test]
fn policy_listed_verb_forms_are_not_guessed() {
    // VERB_EXTRA_FORMS spellings are known verb forms (0.5.0), so the verb
    // guess leaves them alone instead of adding -s.
    let g = guessing();
    for form in ["overate", "stricken", "unseen", "shorn"] {
        assert_eq!(g.third_person_singular(form), form);
    }
    assert_eq!(g.third_person_singular_phrase("overate it"), "overate it");
    // A genuinely unknown verb is still guessed.
    assert_eq!(g.third_person_singular("upsert"), "upserts");
}

#[test]
fn past_does_not_guess_by_default() {
    use std::borrow::Cow;
    let plain = Inflector::new();
    for w in ["upsert", "onboard"] {
        assert!(
            matches!(plain.past_tense(w), Cow::Borrowed(s) if s == w),
            "{w}"
        );
        assert!(
            matches!(plain.past_participle(w), Cow::Borrowed(s) if s == w),
            "{w}"
        );
        assert!(
            matches!(moult::past_tense(w), Cow::Borrowed(s) if s == w),
            "{w}"
        );
    }
}

#[test]
fn guesses_past_of_unknown_verbs() {
    let g = guessing();
    let verbs = include_str!("../src/verbs.txt");
    let unknown = [
        "upsert",
        "onboard",
        "dockerize",
        "dedup",
        "zorbic",
        "flurbs",
    ];
    for w in unknown {
        assert!(
            g.lemmas_for(w, moult::PartOfSpeech::Verb).next().is_none(),
            "{w}"
        );
        assert!(!verbs.lines().any(|v| v == w), "{w}");
    }
    for (input, want) in [
        ("upsert", "upserted"),
        ("onboard", "onboarded"),
        ("dockerize", "dockerized"),
    ] {
        assert_eq!(g.past_tense(input), want, "{input}");
        assert_eq!(g.past_participle(input), want, "{input}");
    }
    // Doubling is unknowable after a single vowel and a consonant, and a final
    // c may take k.
    assert_eq!(g.past_tense("dedup"), "dedup");
    assert_eq!(g.past_participle("dedup"), "dedup");
    assert_eq!(g.past_tense("zorbic"), "zorbic");
    assert_eq!(g.past_participle("zorbic"), "zorbic");
    // Inflected-looking input is refused.
    for w in ["flurbs", "upserted", "upserting", "Upsert", "abc"] {
        assert_eq!(g.past_tense(w), w, "{w}");
        assert_eq!(g.past_participle(w), w, "{w}");
    }
}

#[test]
fn past_guess_never_changes_a_known_verbs_answer() {
    let g = guessing();
    let plain = Inflector::new();
    let verbs = include_str!("../src/verbs.txt");
    for w in verbs.lines() {
        assert_eq!(g.past_tense(w), plain.past_tense(w), "{w}");
        assert_eq!(g.past_participle(w), plain.past_participle(w), "{w}");
    }
    assert_eq!(g.past_tense("take"), "took");
}
