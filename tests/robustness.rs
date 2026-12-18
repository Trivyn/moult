//! Case handling and odd input, through the public API only.

use std::borrow::Cow;

fn sing(w: &str) -> String {
    moult::singularize(w).into_owned()
}
fn plur(w: &str) -> String {
    moult::pluralize(w).into_owned()
}

fn check_third_person_cow(w: &str) {
    for got in [
        moult::third_person_singular(w),
        moult::third_person_singular_phrase(w),
    ] {
        assert_eq!(matches!(got, Cow::Borrowed(_)), got == w, "{w:?}");
    }
}

#[test]
fn case_patterns() {
    assert_eq!(sing("mice"), "mouse");
    assert_eq!(sing("Mice"), "Mouse");
    assert_eq!(sing("MICE"), "MOUSE");
    assert_eq!(plur("mouse"), "mice");
    assert_eq!(plur("Mouse"), "Mice");
    assert_eq!(plur("MOUSE"), "MICE");
    assert_eq!(plur("Box"), "Boxes");
    assert_eq!(plur("BOX"), "BOXes");
    assert_eq!(sing("BOXES"), "BOX");
}

#[test]
fn acronym_plurals() {
    for (plural, single) in [
        ("IDs", "ID"),
        ("ISBNs", "ISBN"),
        ("URLs", "URL"),
        ("OSes", "OS"),
        ("SKUs", "SKU"),
    ] {
        assert_eq!(sing(plural), single);
        assert_eq!(plur(single), plural);
        assert_eq!(plur(plural), plural);
    }
}

#[test]
fn mixed_case_keeps_its_pattern() {
    assert_eq!(plur("iPhone"), "iPhones");
    // The unknown-word fallback reads lower-case ASCII only.
    assert_eq!(sing("iPhones"), "iPhones");
    assert_eq!(plur("eBay"), "eBays");
}

#[test]
fn non_ascii_input_keeps_its_case_and_does_not_panic() {
    assert_eq!(plur("Café"), "Cafés");
    // Not a WordNet plural, and the fallback reads ASCII only.
    assert_eq!(sing("Cafés"), "Cafés");
    assert_eq!(plur("café"), "cafés");
    for w in [
        "CAFÉ",
        "Straße",
        "İstanbul",
        "ÀÉÎÕÜ",
        "日本語",
        "😀s",
        "naïveté",
    ] {
        check_third_person_cow(w);
        let _ = (
            moult::singularize(w),
            moult::pluralize(w),
            moult::is_noun(w),
        );
    }
}

#[test]
fn very_long_words_take_the_allocating_path() {
    for n in [64, 65, 200, 5000] {
        let w = "a".repeat(n);
        check_third_person_cow(&w);
        assert!(!moult::is_noun(&w));
        let _ = (moult::singularize(&w), moult::pluralize(&w));
        let wx = format!("{}s", "x".repeat(n));
        check_third_person_cow(&wx);
        let _ = (moult::singularize(&wx), moult::pluralize(&wx));
        let wu = "É".repeat(n);
        check_third_person_cow(&wu);
        let _ = (moult::singularize(&wu), moult::pluralize(&wu));
    }
    // A long word whose tail is a plural still inflects without panicking.
    let w = format!("{}box", "x".repeat(100));
    assert_eq!(plur(&w), format!("{w}es"));
}

#[test]
fn empty_whitespace_and_single_characters_are_unchanged() {
    for w in [
        "",
        " ",
        "two words",
        "a b",
        "\t",
        "cat\n",
        " cats",
        "é",
        "s",
        "a",
        "I",
        "X",
    ] {
        assert!(matches!(moult::singularize(w), Cow::Borrowed(_)), "{w:?}");
        assert!(matches!(moult::pluralize(w), Cow::Borrowed(_)), "{w:?}");
        assert!(
            matches!(moult::third_person_singular(w), Cow::Borrowed(s) if s == w),
            "{w:?}"
        );
        check_third_person_cow(w);
    }
}

#[test]
fn digits() {
    assert_eq!(plur("3D"), "3Ds");
    assert_eq!(sing("3Ds"), "3D");
    assert_eq!(sing("MP3s"), "MP3");
    assert_eq!(plur("MP3"), "MP3s");
    assert_eq!(sing("123"), "123");
    assert_eq!(plur("123"), "123");
}

#[test]
fn hyphenated_words_are_one_word() {
    // WordNet lists "mother-in-law" with the form "mothers-in-law".
    assert_eq!(sing("mothers-in-law"), "mother-in-law");
    assert_eq!(sing("Mothers-in-Law"), "Mother-in-Law");
    assert_eq!(plur("mother-in-law"), "mothers-in-law");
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
fn random_strings_never_panic() {
    let guessing = moult::Inflector::builder()
        .guess_unknown(true)
        .build()
        .unwrap();
    let plain = moult::Inflector::new();
    let alphabet: Vec<char> = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-' \u{e9}\u{df}\u{130}\u{1F600}"
        .chars()
        .collect();
    // Suffixes that exercise the rules.
    let tails = [
        "s", "es", "ies", "ses", "men", "is", "ves", "oes", "ss", "ys",
    ];
    let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15);
    for i in 0..20_000 {
        let len = (rng.next() % 12) as usize;
        let mut w: String = (0..len)
            .map(|_| alphabet[(rng.next() % alphabet.len() as u64) as usize])
            .collect();
        if i % 3 == 0 {
            w.push_str(tails[(rng.next() % tails.len() as u64) as usize]);
        }
        for inflector in [&plain, &guessing] {
            let (s, p) = (inflector.singularize(&w), inflector.pluralize(&w));
            let t = inflector.third_person_singular(&w);
            let phrase = inflector.third_person_singular_phrase(&w);
            let _ = inflector.is_noun(&w);
            // Valid UTF-8 is guaranteed by the type; the output must also be sane.
            assert!(std::str::from_utf8(s.as_bytes()).is_ok());
            assert!(std::str::from_utf8(p.as_bytes()).is_ok());
            for got in [&t, &phrase] {
                assert!(std::str::from_utf8(got.as_bytes()).is_ok());
                assert_eq!(matches!(got, Cow::Borrowed(_)), **got == w, "{w:?}");
            }
            if !w.chars().any(char::is_alphabetic) {
                assert_eq!(s, w, "{w:?}");
                assert_eq!(p, w, "{w:?}");
                assert_eq!(t, w, "{w:?}");
                assert_eq!(phrase, w, "{w:?}");
            }
        }
        assert_eq!(plain.pluralize(&w), guessing.pluralize(&w), "{w:?}");
        assert_eq!(plain.is_noun(&w), guessing.is_noun(&w), "{w:?}");
    }
}

#[test]
fn cow_is_borrowed_exactly_when_unchanged() {
    for (plural, single) in [("IDs", "ID"), ("SKUs", "SKU"), ("OSes", "OS")] {
        let got = moult::singularize(plural);
        assert_eq!(got, single);
        assert!(matches!(got, Cow::Owned(_)), "{plural} changed, so Owned");
    }
    for w in ["ID", "gas", "laches", "İstanbul", "data"] {
        for got in [
            moult::singularize(w),
            moult::pluralize(w),
            moult::third_person_singular(w),
            moult::third_person_singular_phrase(w),
        ] {
            if got == w {
                assert!(
                    matches!(got, Cow::Borrowed(_)),
                    "{w} unchanged, so Borrowed"
                );
            } else {
                assert!(matches!(got, Cow::Owned(_)), "{w} changed, so Owned");
            }
        }
    }
}

#[test]
fn length_changing_lower_casing_keeps_case() {
    // "İ" lower-cases to two characters.
    let same = moult::singularize("İstanbul");
    assert!(matches!(same, Cow::Borrowed("İstanbul")));
    assert_eq!(plur("İstanbul"), "İstanbuls");
    // A titlecase digraph, sharp s (small and capital) and a final sigma.
    for w in [
        "ǅ", "ǅudo", "Straße", "STRAẞE", "straße", "ΟΔΟΣ", "Οδος", "οδος",
    ] {
        check_third_person_cow(w);
        let (s, p) = (moult::singularize(w), moult::pluralize(w));
        assert!(s.starts_with(&w[..w.char_indices().nth(1).map_or(w.len(), |(i, _)| i)]));
        assert!(p.len() >= w.len() || p == w, "{w}");
    }
    assert_eq!(plur("ΟΔΟΣ"), "ΟΔΟΣs");
    assert_eq!(plur("STRAẞE"), "STRAẞEs");
}

#[test]
fn pluralize_leaves_a_word_ending_in_punctuation_alone() {
    for w in ["dock,", "C++", "cat.", "dock-", "dock)", "dock'", "dock."] {
        check_third_person_cow(w);
        assert!(
            matches!(moult::pluralize(w), Cow::Borrowed(s) if s == w),
            "{w}"
        );
    }
    // A digit is a character a suffix can follow.
    assert_eq!(plur("MP3"), "MP3s");
    assert_eq!(plur("men's"), "men's");
    // Overrides come first, so an override may name a word with punctuation.
    let inflector = moult::Inflector::builder()
        .pair("c++", "c++s")
        .build()
        .unwrap();
    assert_eq!(inflector.pluralize("c++"), "c++s");
    assert_eq!(inflector.pluralize("dock,"), "dock,");
}

#[test]
fn singularize_leaves_a_word_ending_in_punctuation_alone() {
    for guess in [false, true] {
        let inflector = moult::Inflector::builder()
            .guess_unknown(guess)
            .build()
            .unwrap();
        for w in ["docks,", "docks.", "C++", "zorbs,", "gizmos)"] {
            assert!(
                matches!(inflector.singularize(w), Cow::Borrowed(s) if s == w),
                "{w} guess={guess}"
            );
        }
    }
}

#[test]
fn past_results_are_borrowed_exactly_when_unchanged() {
    for w in ["cut", "can", "beware", "", "hello world", "--"] {
        for got in [
            moult::past_tense(w),
            moult::past_participle(w),
            moult::past_tense_phrase(w),
            moult::past_participle_phrase(w),
        ] {
            assert!(matches!(got, Cow::Borrowed(s) if s == w), "{w:?}");
        }
    }
    for w in ["take", "Take", "TAKE", "walk"] {
        assert!(matches!(moult::past_tense(w), Cow::Owned(_)), "{w:?}");
        assert!(matches!(moult::past_participle(w), Cow::Owned(_)), "{w:?}");
    }
}

#[test]
fn past_input_with_whitespace_is_unchanged_and_has_no_forms() {
    // Like `lemmas`, the list functions take one word: anything else is empty.
    for w in ["", " ", "two words", "take ", " take", "a\tb", "\u{a0}"] {
        assert_eq!(moult::past_tense_forms(w).count(), 0, "{w:?}");
        assert_eq!(moult::past_participle_forms(w).count(), 0, "{w:?}");
        assert!(moult::past_tense_forms(w).is_empty(), "{w:?}");
    }
    for w in ["two words", "take ", " take", "a\tb"] {
        assert!(
            matches!(moult::past_tense(w), Cow::Borrowed(s) if s == w),
            "{w:?}"
        );
        assert!(
            matches!(moult::past_participle(w), Cow::Borrowed(s) if s == w),
            "{w:?}"
        );
    }
}

#[test]
fn past_forms_is_an_exact_size_iterator() {
    let forms = moult::past_tense_forms("take");
    assert_eq!(forms.len(), forms.size_hint().0);
    assert_eq!(forms.clone().count(), forms.len());
    assert!(!forms.is_empty());
    assert!(!format!("{forms:?}").is_empty());
}

#[cfg(feature = "senses")]
#[test]
fn sense_lookups_never_panic() {
    use moult::PartOfSpeech::{Adjective, Adverb, Noun, Verb};
    use moult::SynsetId;

    fn check(input: &str) {
        let all: Vec<moult::Sense> = moult::senses(input).collect();
        let by_pos: usize = [Noun, Verb, Adjective, Adverb]
            .iter()
            .map(|&pos| moult::senses_for(input, pos).count())
            .sum();
        assert_eq!(all.len(), by_pos, "{input:?}");
        for sense in all {
            assert!(sense.members().count() > 0, "{input:?}");
            assert!(!sense.gloss().is_empty(), "{input:?}");
            assert_eq!(moult::sense(sense.id()), Some(sense), "{input:?}");
            assert!(!format!("{sense:?}").is_empty());
        }
        // An id parses only from the text it prints as, and resolving it
        // never panics, whether or not WordNet has it.
        if let Ok(id) = input.parse::<SynsetId>() {
            assert_eq!(id.to_string(), input);
            if let Some(sense) = moult::sense(id) {
                assert_eq!(sense.id(), id);
                assert!(!sense.gloss().is_empty());
            }
        }
    }

    for input in [
        "",
        " ",
        "\t",
        "\n",
        "\0",
        "|",
        "order\t07183274-n",
        "order\n",
        "\norder",
        "order|purchase order",
        "purchase order\0",
        "07183274-n",
        "oewn-07183274-n",
        "oewn-99999999-s",
        "oewn-",
        "CAFÉ",
        "Straße",
        "İstanbul",
        "ΟΔΟΣ",
        "日本語",
        "😀",
        "\u{a0}",
    ] {
        check(input);
    }
    for n in [64, 65, 200, 5000] {
        for unit in ["a", "É", "a b ", "\t", "order "] {
            check(&unit.repeat(n));
        }
    }

    let alphabet: Vec<char> = "abcdeorstABCDEORST0123456789-' \t\n|\0\u{e9}\u{df}\u{130}\u{1F600}"
        .chars()
        .collect();
    let words = ["order", "port", "state", "purchase order", "oewn-"];
    let letters = ['n', 'v', 'a', 's', 'r', 'x', 'N'];
    let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15);
    for i in 0..20_000 {
        let len = (rng.next() % 12) as usize;
        let tail: String = (0..len)
            .map(|_| alphabet[(rng.next() % alphabet.len() as u64) as usize])
            .collect();
        let input = match i % 4 {
            // A lemma with something after it, or before it.
            0 => format!(
                "{}{tail}",
                words[(rng.next() % words.len() as u64) as usize]
            ),
            1 => format!(
                "{tail}{}",
                words[(rng.next() % words.len() as u64) as usize]
            ),
            // A well-formed id, or nearly one.
            2 => format!(
                "oewn-{:08}-{}",
                rng.next() % 150_000_000,
                letters[(rng.next() % letters.len() as u64) as usize]
            ),
            _ => tail,
        };
        check(&input);
    }
}
