//! The forms a verb spelling can take, and a small set of them.

use core::fmt;
use core::ops::{BitOr, BitOrAssign};

/// One form of an English verb.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum VerbForm {
    /// The base form, the infinitive ("take", "be").
    Base,
    /// The present tense other than the third person singular ("take",
    /// "am", "are").
    Present,
    /// The third person singular present ("takes", "is").
    ThirdPersonSingular,
    /// The past tense ("took", "was").
    Past,
    /// The past participle ("taken", "been").
    PastParticiple,
    /// The present participle ("taking", "being").
    PresentParticiple,
}

/// Every form, in declaration order.
const ALL: [VerbForm; 6] = [
    VerbForm::Base,
    VerbForm::Present,
    VerbForm::ThirdPersonSingular,
    VerbForm::Past,
    VerbForm::PastParticiple,
    VerbForm::PresentParticiple,
];

/// A set of [`VerbForm`]s: the readings one spelling has as a form of one
/// lemma. It is `Copy`, and [`iter`](Self::iter) yields the forms in
/// declaration order.
///
/// ```
/// use moult::{VerbForm, VerbForms};
/// let forms = VerbForms::PAST | VerbForms::PAST_PARTICIPLE;
/// assert!(forms.contains(VerbForm::Past));
/// assert!(!forms.contains(VerbForm::Base));
/// assert_eq!(forms.iter().collect::<Vec<_>>(), [VerbForm::Past, VerbForm::PastParticiple]);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct VerbForms(u8);

impl VerbForms {
    /// Only [`VerbForm::Base`].
    pub const BASE: VerbForms = VerbForms::of(VerbForm::Base);
    /// Only [`VerbForm::Present`].
    pub const PRESENT: VerbForms = VerbForms::of(VerbForm::Present);
    /// Only [`VerbForm::ThirdPersonSingular`].
    pub const THIRD_PERSON_SINGULAR: VerbForms = VerbForms::of(VerbForm::ThirdPersonSingular);
    /// Only [`VerbForm::Past`].
    pub const PAST: VerbForms = VerbForms::of(VerbForm::Past);
    /// Only [`VerbForm::PastParticiple`].
    pub const PAST_PARTICIPLE: VerbForms = VerbForms::of(VerbForm::PastParticiple);
    /// Only [`VerbForm::PresentParticiple`].
    pub const PRESENT_PARTICIPLE: VerbForms = VerbForms::of(VerbForm::PresentParticiple);

    const fn of(form: VerbForm) -> VerbForms {
        VerbForms(1 << form as u8)
    }

    /// The set with no form.
    pub const fn empty() -> VerbForms {
        VerbForms(0)
    }

    /// The forms in `self`, `other` or both.
    pub const fn union(self, other: VerbForms) -> VerbForms {
        VerbForms(self.0 | other.0)
    }

    /// Whether `form` is in the set.
    pub const fn contains(self, form: VerbForm) -> bool {
        self.0 & VerbForms::of(form).0 != 0
    }

    /// Whether the set has no form.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The number of forms in the set.
    pub const fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    /// The forms in the set, in declaration order.
    pub fn iter(self) -> impl Iterator<Item = VerbForm> {
        ALL.into_iter().filter(move |&form| self.contains(form))
    }
}

impl From<VerbForm> for VerbForms {
    fn from(form: VerbForm) -> VerbForms {
        VerbForms::of(form)
    }
}

impl BitOr for VerbForms {
    type Output = VerbForms;

    fn bitor(self, other: VerbForms) -> VerbForms {
        self.union(other)
    }
}

impl BitOrAssign for VerbForms {
    fn bitor_assign(&mut self, other: VerbForms) {
        *self = self.union(other);
    }
}

impl fmt::Debug for VerbForms {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_form_has_its_own_bit_and_iterates_in_order() {
        let mut all = VerbForms::empty();
        for (i, form) in ALL.into_iter().enumerate() {
            let one = VerbForms::from(form);
            assert_eq!(one.len(), 1);
            assert!(!all.contains(form));
            all |= one;
            assert_eq!(all.len(), i + 1);
        }
        assert!(all.iter().eq(ALL));
        assert!(VerbForms::empty().is_empty());
        assert_eq!(VerbForms::default(), VerbForms::empty());
        assert_eq!(
            alloc::format!("{:?}", VerbForms::BASE | VerbForms::PAST),
            "{Base, Past}"
        );
    }
}
