//! Verb readings: each verb lemma a spelling can be a form of, with the forms
//! it can be, as a fixed-size list that borrows its text like [`Lemmas`].
//!
//! [`Lemmas`]: crate::Lemmas

use crate::inflector::Inflector;
use crate::lemma;
use crate::policy::{VERB_EXTRA_FORMS, VERB_PARTS};
use crate::pos::{PartOfSpeech, LEMMA_CAPACITY};
use crate::verb_form::{VerbForm, VerbForms};

/// One reading of a verb spelling: a lemma, in lower case, and the forms the
/// spelling can be as that lemma's form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VerbReading<'a> {
    /// The lemma, in lower case, as in [`Lemma::text`](crate::Lemma::text).
    pub lemma: &'a str,
    /// The forms of `lemma` the spelling can be; never empty.
    pub forms: VerbForms,
}

/// The verb readings of one word, from [`Inflector::verb_readings`]. An
/// iterator of [`VerbReading`] in the order of the word's verb candidates
/// from [`Inflector::lemmas_for`]. It has fixed storage and borrows its lemma
/// text.
#[derive(Clone, Debug)]
pub struct VerbReadings<'a> {
    items: [Option<VerbReading<'a>>; LEMMA_CAPACITY],
    len: usize,
    next: usize,
}

impl<'a> VerbReadings<'a> {
    fn new() -> Self {
        VerbReadings {
            items: [None; LEMMA_CAPACITY],
            len: 0,
            next: 0,
        }
    }

    /// Adds a reading. The lemmas come from one candidate list, which never
    /// holds more than LEMMA_CAPACITY entries or the same lemma twice.
    fn push(&mut self, reading: VerbReading<'a>) {
        if self.len < LEMMA_CAPACITY {
            self.items[self.len] = Some(reading);
            self.len += 1;
        }
    }

    /// The number of readings not yet yielded.
    pub fn len(&self) -> usize {
        self.len - self.next
    }

    /// Whether no reading is left.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The next reading, without consuming it.
    pub fn first(&self) -> Option<VerbReading<'a>> {
        self.items[..self.len].get(self.next).copied().flatten()
    }
}

impl<'a> Iterator for VerbReadings<'a> {
    type Item = VerbReading<'a>;

    fn next(&mut self) -> Option<VerbReading<'a>> {
        let reading = self.first()?;
        self.next += 1;
        Some(reading)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }
}

impl ExactSizeIterator for VerbReadings<'_> {}

/// The readings of `word`, lower-cased as `key`: one per verb candidate of
/// `lemmas_for` that has any.
pub(crate) fn collect<'a>(inflector: &'a Inflector, word: &str, key: &str) -> VerbReadings<'a> {
    let mut out = VerbReadings::new();
    for lemma in lemma::collect(inflector, word, key, Some(PartOfSpeech::Verb)) {
        let forms = listed(lemma.text, key).unwrap_or_else(|| shape(inflector, lemma.text, key));
        if !forms.is_empty() {
            out.push(VerbReading {
                lemma: lemma.text,
                forms,
            });
        }
    }
    out
}

/// The forms a policy row gives `form` as a form of `lemma`.
fn listed(lemma: &str, form: &str) -> Option<VerbForms> {
    if let Ok(i) = VERB_PARTS.binary_search_by(|&(l, f, _)| (l, f).cmp(&(lemma, form))) {
        return Some(VERB_PARTS[i].2);
    }
    VERB_EXTRA_FORMS
        .binary_search_by(|&(f, l, _)| (f, l).cmp(&(form, lemma)))
        .ok()
        .map(|i| VERB_EXTRA_FORMS[i].2)
}

/// Whether a policy row gives `lemma` a past or past participle, which
/// blocks the regular `-ed` reading.
fn has_past_rows(lemma: &str) -> bool {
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

/// The forms the shape of `key` gives as a form of `lemma` (both lower
/// case), when no policy row lists the pair.
fn shape(inflector: &Inflector, lemma: &str, key: &str) -> VerbForms {
    if key == lemma {
        return VerbForms::BASE | VerbForms::PRESENT;
    }
    let mut forms = VerbForms::empty();
    if key.ends_with("ing") {
        forms |= VerbForms::PRESENT_PARTICIPLE;
    }
    if inflector.is_third_person_of(lemma, key) {
        forms |= VerbForms::THIRD_PERSON_SINGULAR;
    }
    if key.ends_with("ed") && !has_past_rows(lemma) {
        forms |= VerbForms::PAST | VerbForms::PAST_PARTICIPLE;
    }
    forms
}
