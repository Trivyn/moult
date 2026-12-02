//! The forms of one verb slot, as a fixed-size list like [`Lemmas`].
//!
//! [`Lemmas`]: crate::Lemmas

use alloc::borrow::Cow;

/// The most forms one slot lists.
pub(crate) const FORMS_CAPACITY: usize = 4;

/// The forms of one verb in one slot (the past tense or the past participle),
/// from [`Inflector::past_tense_forms`] and
/// [`Inflector::past_participle_forms`]. An iterator of [`Cow`] strings: the
/// canonical form first, then the other forms, each keeping the input's case.
/// Every item of a lower-case WordNet verb reads back through
/// [`Inflector::verb_readings`] as a reading of the verb in that slot; the
/// [crate docs](crate#past-tense-and-past-participle) list the exceptions. It has fixed storage; its items borrow the input
/// when they equal it.
///
/// [`Inflector::past_tense_forms`]: crate::Inflector::past_tense_forms
/// [`Inflector::past_participle_forms`]: crate::Inflector::past_participle_forms
/// [`Inflector::verb_readings`]: crate::Inflector::verb_readings
#[derive(Clone, Debug)]
pub struct InflectedForms<'a> {
    items: [Option<Cow<'a, str>>; FORMS_CAPACITY],
    len: usize,
    next: usize,
}

impl<'a> InflectedForms<'a> {
    /// No forms.
    pub(crate) fn new() -> Self {
        InflectedForms {
            items: [None, None, None, None],
            len: 0,
            next: 0,
        }
    }

    /// Adds a form unless it is already there, so the first position wins.
    pub(crate) fn push(&mut self, form: Cow<'a, str>) {
        if self.items[..self.len]
            .iter()
            .any(|item| item.as_deref() == Some(&*form))
        {
            return;
        }
        debug_assert!(self.len < FORMS_CAPACITY, "too many forms");
        if self.len < FORMS_CAPACITY {
            self.items[self.len] = Some(form);
            self.len += 1;
        }
    }

    /// The number of forms not yet yielded.
    pub fn len(&self) -> usize {
        self.len - self.next
    }

    /// Whether no form is left.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<'a> Iterator for InflectedForms<'a> {
    type Item = Cow<'a, str>;

    fn next(&mut self) -> Option<Cow<'a, str>> {
        if self.next >= self.len {
            return None;
        }
        let form = self.items[self.next].take();
        self.next += 1;
        form
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }
}

impl ExactSizeIterator for InflectedForms<'_> {}
