//! Third person singular resolution after the caller's overrides.

use alloc::borrow::Cow;

use crate::inflector::{is_inert, Inflector};
use crate::lookup::find;
use crate::pos::PartOfSpeech::Verb;
use crate::{data, policy, rules};

/// How steps 1 to 5 form the third person singular of a verb.
enum Third {
    /// A listed form.
    Listed(&'static str),
    /// The suffix rule, with `-es` after consonant + `o` when set.
    Rule(bool),
}

/// Steps 1 to 5 for `word`, lower-cased as `key`. `None` keeps the input.
fn plan(inflector: &Inflector, word: &str, key: &str, guess_unknown: bool) -> Option<Third> {
    if is_inert(word) || !word.ends_with(char::is_alphanumeric) {
        return None;
    }
    if policy::MODALS.binary_search(&key).is_ok() {
        return None;
    }
    if let Ok(i) = policy::THIRD_PERSON.binary_search_by(|&(v, _)| v.cmp(key)) {
        return Some(Third::Listed(policy::THIRD_PERSON[i].1));
    }
    if find(data::VERBS, key)
        .or_else(|| find(data::VERB_NAMES, key))
        .is_some()
    {
        return Some(Third::Rule(policy::O_ES.binary_search(&key).is_ok()));
    }
    if guess_unknown && guessable(inflector, word) {
        return Some(Third::Rule(false));
    }
    None
}

/// Whether the opt-in guess may inflect the unknown verb `word`: at least
/// four lower-case ASCII letters, not ending in `s` (except `ss`), `ed` or
/// `ing`, and with no verb lemma candidate.
pub(crate) fn guessable(inflector: &Inflector, word: &str) -> bool {
    word.len() >= 4
        && word.bytes().all(|b| b.is_ascii_lowercase())
        && !(word.ends_with('s') && !word.ends_with("ss"))
        && !word.ends_with("ed")
        && !word.ends_with("ing")
        && inflector.lemmas_for(word, Verb).is_empty()
}

/// Steps 1 to 5 for `word`, lower-cased as `key`. `None` keeps the input.
pub(crate) fn resolve(
    inflector: &Inflector,
    word: &str,
    key: &str,
    guess_unknown: bool,
) -> Option<Cow<'static, str>> {
    plan(inflector, word, key, guess_unknown).map(|third| match third {
        Third::Listed(form) => Cow::Borrowed(form),
        Third::Rule(o_es) => Cow::Owned(rules::third_person(key, o_es)),
    })
}

/// Whether steps 1 to 5 give the lower-case verb `key` the lower-case `form`,
/// without building the form.
pub(crate) fn is_third_person(
    inflector: &Inflector,
    key: &str,
    guess_unknown: bool,
    form: &str,
) -> bool {
    match plan(inflector, key, key, guess_unknown) {
        Some(Third::Listed(listed)) => listed == form,
        Some(Third::Rule(o_es)) => rules::is_third_person(key, o_es, form),
        None => false,
    }
}
