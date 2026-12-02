//! Past tense and past participle resolution after the caller's overrides.
//!
//! The generator (`xtask/src/classes.rs`, `Policy::runtime_past` and
//! `validate_past`) checks the policy lists against these rules, so the two
//! must stay in step.

use alloc::borrow::Cow;

use crate::data;
use crate::inflector::{is_inert, Inflector};
use crate::lookup::find;
use crate::policy::{
    MODALS, PAST_CHOICE, PAST_DEFECTIVE, PAST_DOUBLE, PAST_SINGLE, PAST_VARIANTS, VERB_EXTRA_FORMS,
    VERB_PARTS,
};
use crate::rules::regular_past;
use crate::verb::guessable;
use crate::verb_form::{VerbForm, VerbForms};

/// One of the two past slots of a verb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    /// The past tense ("took").
    Past,
    /// The past participle ("taken").
    Participle,
}

impl Slot {
    fn form(self) -> VerbForm {
        match self {
            Slot::Past => VerbForm::Past,
            Slot::Participle => VerbForm::PastParticiple,
        }
    }

    /// This slot's form of a `PAST_CHOICE` row's `(past, participle)`.
    fn of(self, (past, participle): (&'static str, &'static str)) -> &'static str {
        match self {
            Slot::Past => past,
            Slot::Participle => participle,
        }
    }
}

/// How steps 1 to 5 form the past of a verb.
enum Plan {
    /// The lemma has past rows: the `PAST_CHOICE` row's forms, if any, else
    /// the first row of the slot.
    Listed(Option<(&'static str, &'static str)>),
    /// A known verb without past rows: the `PAST_CHOICE` row's forms, if any,
    /// else the regular past, doubled when `double` is set. `wn_doubled` is
    /// whether WordNet lists the doubled past.
    Regular {
        choice: Option<(&'static str, &'static str)>,
        double: bool,
        wn_doubled: bool,
    },
    /// An unknown verb the opt-in guess accepts: the regular past, undoubled.
    Guess,
}

/// Steps 1 to 5 for `word`, lower-cased as `key`. `None` keeps the input.
fn plan(inflector: &Inflector, word: &str, key: &str, guess_unknown: bool) -> Option<Plan> {
    if is_inert(word) || !word.ends_with(char::is_alphanumeric) {
        return None;
    }
    if MODALS.binary_search(&key).is_ok() || PAST_DEFECTIVE.binary_search(&key).is_ok() {
        return None;
    }
    let choice = PAST_CHOICE
        .binary_search_by(|row| row.0.cmp(key))
        .ok()
        .map(|i| (PAST_CHOICE[i].1, PAST_CHOICE[i].2));
    if has_past_rows(key) {
        return Some(Plan::Listed(choice));
    }
    if choice.is_some()
        || find(data::VERBS, key)
            .or_else(|| find(data::VERB_NAMES, key))
            .is_some()
    {
        let wn_doubled = wn_doubled(key);
        let double = PAST_DOUBLE.binary_search(&key).is_ok()
            || (wn_doubled && !key.ends_with('l') && PAST_SINGLE.binary_search(&key).is_err());
        return Some(Plan::Regular {
            choice,
            double,
            wn_doubled,
        });
    }
    if guess_unknown && guessable(inflector, word) && !doubling_unknowable(key) {
        return Some(Plan::Guess);
    }
    None
}

/// The canonical lower-case form `plan` gives `key` in `slot`.
fn canonical(plan: &Plan, key: &str, slot: Slot) -> Option<Cow<'static, str>> {
    match *plan {
        Plan::Listed(Some(choice))
        | Plan::Regular {
            choice: Some(choice),
            ..
        } => Some(Cow::Borrowed(slot.of(choice))),
        // The generator guarantees a row in each slot of a lemma with past rows.
        Plan::Listed(None) => slot_rows(key, slot.form()).next().map(Cow::Borrowed),
        Plan::Regular { double, .. } => Some(Cow::Owned(regular_past(key, double))),
        Plan::Guess => Some(Cow::Owned(regular_past(key, false))),
    }
}

/// The lower-case form of `word` (lower-cased as `key`) in `slot` after the
/// overrides. `None` keeps the input.
pub(crate) fn resolve(
    inflector: &Inflector,
    word: &str,
    key: &str,
    slot: Slot,
    guess_unknown: bool,
) -> Option<Cow<'static, str>> {
    canonical(&plan(inflector, word, key, guess_unknown)?, key, slot)
}

/// Calls `each` with every lower-case form of `word` (lower-cased as `key`)
/// in `slot` after the overrides, the canonical one first, possibly more than
/// once. Calls it never when the input is kept.
///
/// A lemma with past rows has its `PAST_CHOICE` form, then its rows of the
/// slot. Any other known verb has its canonical past, then WordNet's doubled
/// past where the canonical one is single (the British "travelled"), then
/// its `PAST_VARIANTS` rows. The generator checks that these cover every
/// WordNet `-ed` row of the lemma.
pub(crate) fn each_form(
    inflector: &Inflector,
    word: &str,
    key: &str,
    slot: Slot,
    guess_unknown: bool,
    mut each: impl FnMut(&str),
) {
    let Some(plan) = plan(inflector, word, key, guess_unknown) else {
        return;
    };
    if let Some(form) = canonical(&plan, key, slot) {
        each(&form);
    }
    match plan {
        Plan::Listed(_) => slot_rows(key, slot.form()).for_each(each),
        Plan::Regular {
            double, wn_doubled, ..
        } => {
            if wn_doubled && !double {
                each(&regular_past(key, true));
            }
            PAST_VARIANTS
                .iter()
                .filter(|row| row.1 == key)
                .for_each(|row| each(row.0));
        }
        Plan::Guess => {}
    }
}

/// The forms of `lemma`'s policy rows in the slot `form`: [`VERB_PARTS`] rows
/// in table order, then [`VERB_EXTRA_FORMS`] rows in table order.
fn slot_rows(lemma: &str, form: VerbForm) -> impl Iterator<Item = &'static str> + '_ {
    let start = VERB_PARTS.partition_point(|row| row.0 < lemma);
    let parts = VERB_PARTS[start..]
        .iter()
        .take_while(move |row| row.0 == lemma)
        .filter(move |row| row.2.contains(form))
        .map(|row| row.1);
    let extra = VERB_EXTRA_FORMS
        .iter()
        .filter(move |row| row.1 == lemma && row.2.contains(form))
        .map(|row| row.0);
    parts.chain(extra)
}

/// Whether a policy row gives `lemma` a past or past participle, which
/// blocks the regular `-ed` reading and the regular past.
pub(crate) fn has_past_rows(lemma: &str) -> bool {
    let past = |forms: VerbForms| {
        forms.contains(VerbForm::Past) || forms.contains(VerbForm::PastParticiple)
    };
    let start = VERB_PARTS.partition_point(|row| row.0 < lemma);
    VERB_PARTS[start..]
        .iter()
        .take_while(|row| row.0 == lemma)
        .any(|row| past(row.2))
        || VERB_EXTRA_FORMS
            .iter()
            .any(|row| row.1 == lemma && past(row.2))
}

/// Whether `key` ends in a consonant other than `w`, `x` or `y` and WordNet
/// lists its doubled past ("stopped"; a final `c` takes `k`: "panicked").
/// The doubled spelling is compared without being built.
fn wn_doubled(key: &str) -> bool {
    let Some(&last) = key.as_bytes().last() else {
        return false;
    };
    if !last.is_ascii_lowercase() || b"aeiouwxy".contains(&last) {
        return false;
    }
    let tail = if last == b'c' {
        *b"ked"
    } else {
        [last, b'e', b'd']
    };
    let doubled = key.bytes().chain(tail);
    data::VERB_FORMS
        .binary_search_by(|&(form, lemma)| {
            form.bytes()
                .cmp(doubled.clone())
                .then_with(|| lemma.cmp(key))
        })
        .is_ok()
}

/// Whether the regular past of an unknown verb cannot be told from its
/// spelling: a final `c` may take `k` ("panicked"), and a single vowel before
/// a final consonant other than `w`, `x` or `y` may double it ("stopped") or
/// not ("visited").
fn doubling_unknowable(key: &str) -> bool {
    let vowel = |c: u8| b"aeiou".contains(&c);
    match key.as_bytes() {
        [.., b'c'] => true,
        [.., before, v, last] => {
            !vowel(*before) && vowel(*v) && !vowel(*last) && !b"wxy".contains(last)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubling_is_unknowable_only_after_one_vowel_or_a_final_c() {
        for w in ["dedup", "zorbic", "blog", "regex"] {
            assert_eq!(doubling_unknowable(w), w != "regex", "{w}");
        }
        for w in ["upsert", "onboard", "dockerize", "refeed", "unbow", "agree"] {
            assert!(!doubling_unknowable(w), "{w}");
        }
    }

    #[test]
    fn wordnet_doubling_is_found_without_building_the_form() {
        for (w, want) in [
            ("stop", true),
            ("panic", true),
            ("travel", true),
            ("visit", false),
            ("play", false),
            ("", false),
        ] {
            assert_eq!(wn_doubled(w), want, "{w}");
        }
    }
}
