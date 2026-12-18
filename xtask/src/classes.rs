//! Ambiguity analysis: where the rules and WordNet's forms leave more than
//! one answer, and which of those the policy lists already settle.

use std::collections::{BTreeMap, BTreeSet};

use crate::policy;
use crate::pos::{PartOfSpeech, LEMMA_CAPACITY};
use crate::rules::{
    adjective_stems, checked_singular, has_plural_shape, plural, regular_past, singular_candidates,
    third_person, verb_stems,
};
use crate::verb_form::{VerbForm, VerbForms};
use crate::wordnet::{PosTables, Wordnet, LEMMA_POS};

/// The policy lists the analysis consults.
pub struct Policy<'a> {
    pub invariant: &'a [&'a str],
    pub irregular: &'a [(&'a str, &'a str)],
    pub singular_choice: &'a [(&'a str, &'a str)],
    pub plural_choice: &'a [(&'a str, &'a str)],
    pub excluded: &'a [(&'a str, &'a str)],
    pub man_regular: &'a [&'a str],
    pub ch_regular: &'a [&'a str],
    pub s_regular: &'a [&'a str],
    pub lemma_choice: &'a [(&'a str, PartOfSpeech, &'a str)],
    pub modals: &'a [&'a str],
    pub third_person: &'a [(&'a str, &'a str)],
    pub o_es: &'a [&'a str],
    pub o_s: &'a [&'a str],
    pub third_person_excluded: &'a [(&'a str, &'a str)],
    pub lemma_excluded: &'a [(&'a str, PartOfSpeech, &'a str)],
    /// `(lemma, form, forms)` rows of `VERB_PARTS`.
    pub verb_parts: &'a [(&'a str, &'a str, VerbForms)],
    /// `(form, lemma, forms)` rows of `VERB_EXTRA_FORMS`.
    pub verb_extra_forms: &'a [(&'a str, &'a str, VerbForms)],
    pub past_choice: &'a [(&'a str, &'a str, &'a str)],
    pub past_double: &'a [&'a str],
    pub past_single: &'a [&'a str],
    pub past_defective: &'a [&'a str],
    pub past_variants: &'a [(&'a str, &'a str)],
}

impl Policy<'static> {
    pub fn builtin() -> Policy<'static> {
        Policy {
            invariant: policy::INVARIANT,
            irregular: policy::IRREGULAR,
            singular_choice: policy::SINGULAR_CHOICE,
            plural_choice: policy::PLURAL_CHOICE,
            excluded: policy::EXCLUDED_FORMS,
            man_regular: policy::MAN_REGULAR,
            ch_regular: policy::CH_REGULAR,
            s_regular: policy::S_REGULAR,
            lemma_choice: policy::LEMMA_CHOICE,
            lemma_excluded: policy::LEMMA_EXCLUDED,
            modals: policy::MODALS,
            third_person: policy::THIRD_PERSON,
            o_es: policy::O_ES,
            o_s: policy::O_S,
            third_person_excluded: policy::THIRD_PERSON_EXCLUDED,
            verb_parts: policy::VERB_PARTS,
            verb_extra_forms: policy::VERB_EXTRA_FORMS,
            past_choice: policy::PAST_CHOICE,
            past_double: policy::PAST_DOUBLE,
            past_single: policy::PAST_SINGLE,
            past_defective: policy::PAST_DEFECTIVE,
            past_variants: policy::PAST_VARIANTS,
        }
    }
}

impl<'a> Policy<'a> {
    fn has_invariant(&self, w: &str) -> bool {
        self.invariant.contains(&w)
    }

    /// The plural the rules give `lemma` (the runtime's fallback in pluralize).
    fn rule_plural(&self, wn: &Wordnet, lemma: &str) -> String {
        plural(
            lemma,
            |w| wn.is_noun(w),
            |w| self.man_regular.contains(&w),
            |w| self.ch_regular.contains(&w),
        )
    }

    /// The plural the runtime gives `lemma`: the irregular pairs, the plural
    /// choices, WordNet's surviving forms, then the rules.
    fn runtime_plural(&self, wn: &Wordnet, lemma: &str) -> String {
        if let Some((_, p)) = self.irregular.iter().find(|(s, _)| *s == lemma) {
            return p.to_string();
        }
        if let Some((_, p)) = self.plural_choice.iter().find(|(k, _)| *k == lemma) {
            return p.to_string();
        }
        if let Some((f, _)) = wn
            .forms
            .iter()
            .find(|(f, l)| l == lemma && !self.excluded.contains(&(l.as_str(), f.as_str())))
        {
            return f.clone();
        }
        self.rule_plural(wn, lemma)
    }

    /// The third person singular the runtime gives a known verb lemma.
    fn runtime_third_person(&self, lemma: &str) -> String {
        if self.modals.contains(&lemma) {
            return lemma.to_string();
        }
        if let Some((_, form)) = self.third_person.iter().find(|(v, _)| *v == lemma) {
            return form.to_string();
        }
        third_person(lemma, self.o_es.contains(&lemma))
    }

    /// The forms of `lemma`'s rows in `slot`: [`policy::VERB_PARTS`] rows in
    /// table order, then [`policy::VERB_EXTRA_FORMS`] rows in table order.
    fn slot_rows(&self, lemma: &str, slot: VerbForm) -> Vec<&'a str> {
        let parts = self.verb_parts.iter().map(|&(l, f, forms)| (l, f, forms));
        let extra = self
            .verb_extra_forms
            .iter()
            .map(|&(f, l, forms)| (l, f, forms));
        parts
            .chain(extra)
            .filter(|&(l, _, forms)| l == lemma && forms.contains(slot))
            .map(|(_, f, _)| f)
            .collect()
    }

    /// The doubled past WordNet lists for `lemma`, if its last letter is a
    /// consonant other than `w`, `x` or `y` (a final `c` takes `k`), and
    /// LEMMA_EXCLUDED leaves the row in the generated tables the runtime reads.
    fn wn_doubled(&self, wn: &Wordnet, lemma: &str) -> Option<String> {
        let last = lemma.chars().last()?;
        if !past_double_cons(last) {
            return None;
        }
        let form = if last == 'c' {
            format!("{lemma}ked")
        } else {
            format!("{lemma}{last}ed")
        };
        let excluded = self
            .lemma_excluded
            .contains(&(form.as_str(), PartOfSpeech::Verb, lemma));
        (!excluded && wn.verb.forms.contains(&(form.clone(), lemma.to_string()))).then_some(form)
    }

    /// Whether WordNet's doubling is kept as the American spelling.
    fn keeps_wn_doubling(&self, wn: &Wordnet, lemma: &str) -> bool {
        self.wn_doubled(wn, lemma).is_some()
            && !lemma.ends_with('l')
            && !self.past_single.contains(&lemma)
    }

    /// Whether the American past of `lemma` doubles its final consonant.
    fn doubles(&self, wn: &Wordnet, lemma: &str) -> bool {
        self.past_double.contains(&lemma) || self.keeps_wn_doubling(wn, lemma)
    }

    /// The British doubling WordNet lists when the canonical past is single.
    fn british_doubling(&self, wn: &Wordnet, lemma: &str) -> Option<String> {
        self.wn_doubled(wn, lemma)
            .filter(|_| !self.keeps_wn_doubling(wn, lemma) && !self.past_double.contains(&lemma))
    }

    /// The `(past, participle)` the runtime gives a known verb lemma: its
    /// PAST_CHOICE row, else its first rows, else the regular past.
    fn runtime_past(&self, wn: &Wordnet, lemma: &str) -> (String, String) {
        if self.past_defective.contains(&lemma) {
            return (lemma.to_string(), lemma.to_string());
        }
        if let Some(&(_, p, pp)) = self.past_choice.iter().find(|r| r.0 == lemma) {
            return (p.to_string(), pp.to_string());
        }
        let first = |slot| self.slot_rows(lemma, slot).first().map(|f| f.to_string());
        match (first(VerbForm::Past), first(VerbForm::PastParticiple)) {
            (Some(p), Some(pp)) => (p, pp),
            _ => {
                let r = regular_past(lemma, self.doubles(wn, lemma));
                (r.clone(), r)
            }
        }
    }

    fn singular_choice(&self, w: &str) -> bool {
        self.singular_choice.iter().any(|(k, _)| *k == w)
    }

    /// Whether any list settles singularizing `input`.
    fn settles_singular(&self, input: &str) -> bool {
        self.has_invariant(input)
            || self.singular_choice(input)
            || self.irregular.iter().any(|(_, p)| *p == input)
    }

    /// Whether singularize keeps the known noun `w`, by the runtime's order:
    /// the invariant list, the irregular plurals, the singular choices, the
    /// WordNet forms, and the checked rules; a noun none of them reduces is
    /// kept.
    fn keeps_noun(&self, wn: &Wordnet, w: &str) -> bool {
        if self.has_invariant(w) {
            return true;
        }
        if self.irregular.iter().any(|(_, p)| *p == w) {
            return false;
        }
        if let Some((_, out)) = self.singular_choice.iter().find(|(k, _)| *k == w) {
            return *out == w;
        }
        if let Some((_, lemma)) = wn
            .forms
            .iter()
            .find(|(f, l)| f == w && !self.excluded.contains(&(l.as_str(), f.as_str())))
        {
            return lemma == w;
        }
        checked_singular(w, |x| wn.is_noun(x), |x| self.man_regular.contains(&x)).is_none()
    }

    /// Whether WordNet lists a plural form for `lemma` that is not excluded.
    fn has_listed_form(&self, wn: &Wordnet, lemma: &str) -> bool {
        wn.forms
            .iter()
            .any(|(f, l)| l == lemma && !self.excluded.contains(&(l.as_str(), f.as_str())))
    }

    fn lemma_choice(&self, form: &str, pos: PartOfSpeech) -> bool {
        self.lemma_choice
            .iter()
            .any(|(f, p, _)| *f == form && *p == pos)
    }

    fn lemma_excluded(&self, form: &str, pos: PartOfSpeech, lemma: &str) -> bool {
        self.lemma_excluded.contains(&(form, pos, lemma))
    }

    /// The `VERB_PARTS` forms of the pair, if it has a row.
    fn verb_part(&self, lemma: &str, form: &str) -> Option<VerbForms> {
        self.verb_parts
            .iter()
            .find(|&&(l, f, _)| l == lemma && f == form)
            .map(|row| row.2)
    }

    /// Whether a row of either verb table gives `lemma` a past or past
    /// participle, which blocks the regular `-ed` reading. The row for the
    /// form `skip` is left out, to ask what the shape rules give without it.
    fn has_past_rows(&self, lemma: &str, skip: Option<&str>) -> bool {
        let past = |forms: VerbForms| {
            forms.contains(VerbForm::Past) || forms.contains(VerbForm::PastParticiple)
        };
        let parts = self.verb_parts.iter().map(|&(l, f, forms)| (l, f, forms));
        let extra = self
            .verb_extra_forms
            .iter()
            .map(|&(f, l, forms)| (l, f, forms));
        parts
            .chain(extra)
            .any(|(l, f, forms)| l == lemma && Some(f) != skip && past(forms))
    }

    /// The readings the runtime's shape rules give `form` as a form of
    /// `lemma` when no row lists the pair; `blocked` is whether the lemma
    /// has past rows.
    fn shape_forms(&self, lemma: &str, form: &str, blocked: bool) -> VerbForms {
        if form == lemma {
            return VerbForms::BASE | VerbForms::PRESENT;
        }
        let mut forms = VerbForms::empty();
        if form.ends_with("ing") {
            forms |= VerbForms::PRESENT_PARTICIPLE;
        }
        if form == self.runtime_third_person(lemma) {
            forms |= VerbForms::THIRD_PERSON_SINGULAR;
        }
        if form.ends_with("ed") && !blocked {
            forms |= VerbForms::PAST | VerbForms::PAST_PARTICIPLE;
        }
        forms
    }

    fn settles_plural(&self, lemma: &str) -> bool {
        self.has_invariant(lemma)
            || self.plural_choice.iter().any(|(k, _)| *k == lemma)
            || self.irregular.iter().any(|(s, _)| *s == lemma)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Class {
    B1,
    B2,
    C,
    D,
}

impl Class {
    pub fn label(self) -> &'static str {
        match self {
            Class::B1 => "B1",
            Class::B2 => "B2",
            Class::C => "C",
            Class::D => "D",
        }
    }
}

/// One ambiguity: an input and the competing answers, best suggestion first.
pub struct Entry {
    pub class: Class,
    pub input: String,
    /// Candidates ordered by preference; `options[0]` is the suggestion.
    pub options: Vec<String>,
    /// The comment text after the class label.
    pub comment: String,
    pub classified: bool,
}

pub struct Analysis {
    /// `(input, singular)` for class A.
    pub a: Vec<(String, String)>,
    pub a_invariant: usize,
    pub b1: Vec<Entry>,
    pub b2: Vec<Entry>,
    pub c: Vec<Entry>,
    pub d: Vec<Entry>,
    /// `(word, answer with names, answer without)` where counting NAMES as
    /// targets would change the result.
    pub names_collisions: Vec<(String, String, String)>,
    pub o_lemmas: usize,
    pub o_with_oes: usize,
    pub f_lemmas: usize,
    pub f_with_ves: usize,
    /// Class D lemmas whose only form is the doubled-consonant plural.
    pub d_doubling: Vec<String>,
    /// Plural-shaped noun lemmas that singularize keeps and pluralize leaves
    /// unchanged ("thanks", "clothes").
    pub plural_only: Vec<String>,
    /// L1: a listed form, or the word itself, competes with another reading
    /// of the same part of speech. Refused until classified.
    pub l1: Vec<LemmaEntry>,
    /// L2: two or more readings, all from the suffix rules. Reported only.
    pub l2: Vec<LemmaEntry>,
    /// The input with the most candidates across all four parts of speech,
    /// and how many.
    pub max_candidates: (String, usize),
    /// `(lemma, form)` WordNet verb forms that neither a `VERB_PARTS` row nor
    /// the shape rules explain, sorted. Refused until classified.
    pub verb_parts_unclassified: Vec<(String, String)>,
    /// `(lemma, past rows, participle rows)` of lemmas with more than one row
    /// in a past slot and no PAST_CHOICE row. Refused until classified.
    pub past_choice_unclassified: Vec<(String, Vec<String>, Vec<String>)>,
    /// Counts for the report: lemmas with past rows, of those with a
    /// PAST_CHOICE row, and the lemmas without past rows by how they double.
    pub past_with_rows: usize,
    pub past_with_choice: usize,
    pub past_wn_doubled: usize,
    pub past_l_single: usize,
    pub past_double_used: usize,
    pub past_single_used: usize,
    pub problems: Vec<String>,
}

/// One lemmatization ambiguity: an input, a part of speech and the competing
/// lemmas.
pub struct LemmaEntry {
    pub pos: PartOfSpeech,
    pub input: String,
    /// The candidates in the order the runtime tries them before any policy
    /// row: listed forms, rule stems, then the word itself.
    pub candidates: Vec<String>,
    /// The candidate with the most senses in this part of speech; ties keep
    /// the default order.
    pub suggestion: String,
    pub classified: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Src {
    Form,
    Rule,
    Own,
}

/// A part of speech's lemmas and its listed forms after exclusions.
struct PosIndex<'a> {
    pos: PartOfSpeech,
    tab: &'a PosTables,
    by_form: BTreeMap<&'a str, BTreeSet<&'a str>>,
    /// The policy's added forms (verbs only): form to lemmas, in table order.
    extra: BTreeMap<String, Vec<String>>,
}

impl<'a> PosIndex<'a> {
    fn new(wn: &'a Wordnet, pol: &Policy, pos: PartOfSpeech) -> PosIndex<'a> {
        let tab = wn.of(pos);
        let mut by_form: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for (form, lemma) in &tab.forms {
            if !pol.lemma_excluded(form, pos, lemma) {
                by_form.entry(form).or_default().insert(lemma);
            }
        }
        let mut extra: BTreeMap<String, Vec<String>> = BTreeMap::new();
        if pos == PartOfSpeech::Verb {
            for (form, lemma, _) in pol.verb_extra_forms {
                extra
                    .entry(form.to_string())
                    .or_default()
                    .push(lemma.to_string());
            }
        }
        PosIndex {
            pos,
            tab,
            by_form,
            extra,
        }
    }

    /// Whether the runtime reaches the lemma `lemma` from `form` without the
    /// policy's added forms: `form` is that known word itself, a listed form
    /// of it, or a rule stem equal to it.
    fn reaches(&self, form: &str, lemma: &str) -> bool {
        if form == lemma {
            return self.tab.is_known(form);
        }
        if self.by_form.get(form).is_some_and(|l| l.contains(lemma)) {
            return true;
        }
        let mut hit = false;
        let mut rule = |stem: &str| hit |= stem == lemma && self.tab.lemmas.contains(stem);
        match self.pos {
            PartOfSpeech::Verb => verb_stems(form, &mut rule),
            PartOfSpeech::Adjective => adjective_stems(form, &mut rule),
            _ => {}
        }
        hit
    }

    /// The candidates of `w` with where each came from, de-duplicated and in
    /// default order: listed forms (WordNet's, then the policy's added verb
    /// forms), rule stems that are lower-case lemmas (never
    /// a capitalised-only one), `w` itself when it is either.
    fn candidates(&self, w: &str) -> Vec<(String, Src)> {
        let mut out: Vec<(String, Src)> = Vec::new();
        let mut push = |c: &str, src: Src| {
            if !out.iter().any(|(t, _)| t == c) {
                out.push((c.to_string(), src));
            }
        };
        if let Some(lemmas) = self.by_form.get(w) {
            for l in lemmas {
                push(l, Src::Form);
            }
        }
        if let Some(lemmas) = self.extra.get(w) {
            for l in lemmas {
                push(l, Src::Form);
            }
        }
        let mut rule = |stem: &str| {
            if self.tab.lemmas.contains(stem) {
                push(stem, Src::Rule);
            }
        };
        match self.pos {
            PartOfSpeech::Verb => verb_stems(w, &mut rule),
            PartOfSpeech::Adjective => adjective_stems(w, &mut rule),
            _ => {}
        }
        if self.tab.is_known(w) {
            push(w, Src::Own);
        }
        out
    }

    /// Every input worth analysing: the lemmas, the listed forms, and the
    /// regular inflections of every lemma (approximate: it feeds the report
    /// and the capacity check, never the tables).
    fn universe(&self) -> BTreeSet<String> {
        let mut out: BTreeSet<String> = self.tab.lemmas.iter().cloned().collect();
        out.extend(self.tab.capitalised.iter().cloned());
        out.extend(self.by_form.keys().map(|f| f.to_string()));
        out.extend(self.extra.keys().cloned());
        for l in &self.tab.lemmas {
            match self.pos {
                PartOfSpeech::Verb => verb_inflections(l, &mut out),
                PartOfSpeech::Adjective => adjective_inflections(l, &mut out),
                _ => {}
            }
        }
        out
    }
}

/// A last letter after which the past may double: a consonant but `w`, `x`, `y`.
fn past_double_cons(c: char) -> bool {
    is_cons(c) && !matches!(c, 'w' | 'x' | 'y')
}

fn is_cons(c: char) -> bool {
    c.is_ascii_lowercase() && !matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

fn ends_consonant_o(lemma: &str) -> bool {
    lemma
        .strip_suffix('o')
        .is_some_and(|stem| stem.chars().last().is_some_and(is_cons))
}

/// Whether `lemma` ends consonant-vowel-consonant, the last not `w`, `x` or
/// `y`: the shape that doubles its final consonant (stop, big).
fn ends_cvc(lemma: &str) -> bool {
    let c: Vec<char> = lemma.chars().rev().take(3).collect();
    c.len() == 3
        && is_cons(c[0])
        && !matches!(c[0], 'w' | 'x' | 'y')
        && !is_cons(c[1])
        && is_cons(c[2])
}

fn consonant_y(lemma: &str) -> Option<&str> {
    let stem = lemma.strip_suffix('y')?;
    stem.chars().last().filter(|c| is_cons(*c)).map(|_| stem)
}

fn verb_inflections(l: &str, out: &mut BTreeSet<String>) {
    if let Some(stem) = consonant_y(l) {
        out.insert(format!("{stem}ies"));
        out.insert(format!("{stem}ied"));
    } else if l.ends_with(['s', 'x', 'z', 'o']) || l.ends_with("ch") || l.ends_with("sh") {
        out.insert(format!("{l}es"));
    } else {
        out.insert(format!("{l}s"));
    }
    let last = l.chars().last().unwrap_or(' ');
    let doubled = |suffix: &str, out: &mut BTreeSet<String>| {
        if ends_cvc(l) {
            out.insert(format!("{l}{last}{suffix}"));
        }
    };
    if let Some(stem) = l.strip_suffix("ie") {
        out.insert(format!("{l}d"));
        out.insert(format!("{stem}ying"));
    } else if let Some(stem) = l.strip_suffix('e') {
        out.insert(format!("{l}d"));
        if !l.ends_with("ee") && !l.ends_with("ye") && !l.ends_with("oe") {
            out.insert(format!("{stem}ing"));
        } else {
            out.insert(format!("{l}ing"));
        }
    } else {
        if consonant_y(l).is_none() {
            out.insert(format!("{l}ed"));
        }
        out.insert(format!("{l}ing"));
        doubled("ed", out);
        doubled("ing", out);
    }
}

fn adjective_inflections(l: &str, out: &mut BTreeSet<String>) {
    if let Some(stem) = consonant_y(l) {
        out.insert(format!("{stem}ier"));
        out.insert(format!("{stem}iest"));
    } else if l.ends_with('e') {
        out.insert(format!("{l}r"));
        out.insert(format!("{l}st"));
    } else {
        out.insert(format!("{l}er"));
        out.insert(format!("{l}est"));
        if ends_cvc(l) {
            let last = l.chars().last().unwrap_or(' ');
            out.insert(format!("{l}{last}er"));
            out.insert(format!("{l}{last}est"));
        }
    }
}

fn plural_senses(n: u32) -> String {
    format!("{n} {}", if n == 1 { "sense" } else { "senses" })
}

/// Order candidates for singularizing `input`: most senses first, then the
/// smallest change in length (dropping only "s" wins), then byte order.
fn rank_by_senses(wn: &Wordnet, input: &str, mut cands: Vec<String>) -> Vec<String> {
    cands.sort_by(|a, b| {
        wn.senses_of(b)
            .cmp(&wn.senses_of(a))
            .then(
                input
                    .len()
                    .abs_diff(a.len())
                    .cmp(&input.len().abs_diff(b.len())),
            )
            .then(a.cmp(b))
    });
    cands
}

fn common_prefix(a: &str, b: &str) -> usize {
    a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count()
}

fn is_sorted_unique<T: Ord>(keys: impl Iterator<Item = T>) -> bool {
    let keys: Vec<T> = keys.collect();
    keys.windows(2).all(|w| w[0] < w[1])
}

pub fn analyze(wn: &Wordnet, pol: &Policy) -> Analysis {
    let is_noun = |w: &str| wn.is_noun(w);
    let man_regular = |w: &str| pol.man_regular.contains(&w);

    // Forms after the policy exclusions.
    let mut by_form: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut by_lemma: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (form, lemma) in &wn.forms {
        if pol.excluded.contains(&(lemma.as_str(), form.as_str())) {
            continue;
        }
        by_form.entry(form).or_default().insert(lemma);
        by_lemma.entry(lemma).or_default().insert(form);
    }

    // Class A: the input and its stripped form are both nouns.
    let mut a = Vec::new();
    let mut a_invariant = 0;
    for lemma in &wn.nouns {
        if let Some(s) = checked_singular(lemma, is_noun, man_regular) {
            if pol.has_invariant(lemma) {
                a_invariant += 1;
            }
            a.push((lemma.clone(), s));
        }
    }

    // Class B1: two nouns reachable from one rule plural by the rules.
    let mut plurals: BTreeSet<String> = BTreeSet::new();
    for lemma in &wn.nouns {
        plurals.insert(pol.rule_plural(wn, lemma));
    }
    let mut b1 = Vec::new();
    for p in plurals {
        let nouns: BTreeSet<String> = crate::rules::singular_candidates(&p)
            .into_iter()
            .filter(|c| is_noun(c))
            .collect();
        if nouns.len() >= 2 {
            let options = rank_by_senses(wn, &p, nouns.into_iter().collect());
            let comment = options
                .iter()
                .map(|o| format!("{o} ({})", plural_senses(wn.senses_of(o))))
                .collect::<Vec<_>>()
                .join(" | ");
            b1.push(Entry {
                class: Class::B1,
                classified: pol.settles_singular(&p),
                input: p,
                options,
                comment,
            });
        }
    }

    // Classes B2 and C, from the form list.
    let mut b2 = Vec::new();
    let mut c = Vec::new();
    for (form, lemmas) in &by_form {
        let lemmas: Vec<String> = lemmas
            .iter()
            .filter(|l| *l != form)
            .map(|l| l.to_string())
            .collect();
        if lemmas.is_empty() {
            continue;
        }
        let classified = pol.settles_singular(form);
        let options = rank_by_senses(wn, form, lemmas);
        if options.len() >= 2 {
            let comment = options
                .iter()
                .map(|o| format!("{o} ({})", plural_senses(wn.senses_of(o))))
                .collect::<Vec<_>>()
                .join(" | ");
            b2.push(Entry {
                class: Class::B2,
                input: form.to_string(),
                options: options.clone(),
                comment,
                classified,
            });
        }
        if wn.is_noun(form) {
            let mut comment = options
                .iter()
                .map(|o| format!("{o} ({})", plural_senses(wn.senses_of(o))))
                .collect::<Vec<_>>();
            comment.push(format!("{form} ({})", plural_senses(wn.senses_of(form))));
            c.push(Entry {
                class: Class::C,
                input: form.to_string(),
                options,
                comment: comment.join(" | "),
                classified,
            });
        }
    }

    // Class D: a lemma whose plural is ambiguous. (a) It has two or more
    // forms, self-forms included; or (b) its only form is the regular plural
    // with the final consonant doubled (bus, busses).
    let mut d = Vec::new();
    let mut d_doubling = Vec::new();
    for (lemma, forms) in &by_lemma {
        let doubling = |form: &str| {
            lemma
                .chars()
                .last()
                .is_some_and(|ch| form == format!("{lemma}{ch}es"))
        };
        let only_doubling = forms.len() == 1 && forms.iter().all(|f| doubling(f));
        if forms.len() < 2 && !only_doubling {
            continue;
        }
        let mut options: Vec<String> = forms.iter().map(|s| s.to_string()).collect();
        let regular = pol.rule_plural(wn, lemma);
        if !options.contains(&regular) {
            options.push(regular);
        }
        options.sort_by(|x, y| {
            common_prefix(lemma, y)
                .cmp(&common_prefix(lemma, x))
                .then(x.cmp(y))
        });
        if only_doubling {
            d_doubling.push(lemma.to_string());
        }
        d.push(Entry {
            class: Class::D,
            input: lemma.to_string(),
            comment: options.join(" | "),
            options,
            classified: pol.settles_plural(lemma),
        });
    }

    // NAMES collisions avoided.
    let mut names_collisions = Vec::new();
    for w in wn.nouns.iter().chain(wn.names.iter()) {
        let with = checked_singular(w, |x| wn.is_known(x), man_regular);
        let without = checked_singular(w, is_noun, man_regular);
        if with != without {
            names_collisions.push((
                w.clone(),
                with.unwrap_or_default(),
                without.unwrap_or_default(),
            ));
        }
    }
    names_collisions.sort();

    // -o and -f lemmas that WordNet gives an irregular plural.
    let (mut o_lemmas, mut o_with_oes, mut f_lemmas, mut f_with_ves) = (0, 0, 0, 0);
    let empty = BTreeSet::new();
    for lemma in &wn.nouns {
        let forms = by_lemma.get(lemma.as_str()).unwrap_or(&empty);
        if lemma.ends_with('o') {
            o_lemmas += 1;
            if forms.contains(format!("{lemma}es").as_str()) {
                o_with_oes += 1;
            }
        }
        if lemma.ends_with('f') || lemma.ends_with("fe") {
            f_lemmas += 1;
            if forms.iter().any(|f| f.ends_with("ves")) {
                f_with_ves += 1;
            }
        }
    }

    // Plural-shaped lemmas that nothing lists a plural for: pluralize leaves
    // them as the plural they look like.
    let plural_only: Vec<String> = wn
        .nouns
        .iter()
        .filter(|w| {
            has_plural_shape(w)
                && !pol.s_regular.contains(&w.as_str())
                && !pol.settles_plural(w)
                && !pol.has_listed_form(wn, w)
                && pol.keeps_noun(wn, w)
        })
        .cloned()
        .collect();

    let (l1, l2, max_candidates) = analyze_lemmas(wn, pol, &by_form);

    let mut an = Analysis {
        a,
        a_invariant,
        b1,
        b2,
        c,
        d,
        names_collisions,
        o_lemmas,
        o_with_oes,
        f_lemmas,
        f_with_ves,
        d_doubling,
        plural_only,
        l1,
        l2,
        max_candidates,
        verb_parts_unclassified: unclassified_verb_parts(wn, pol),
        past_choice_unclassified: unclassified_past_choice(wn, pol),
        past_with_rows: 0,
        past_with_choice: 0,
        past_wn_doubled: 0,
        past_l_single: 0,
        past_double_used: 0,
        past_single_used: 0,
        problems: Vec::new(),
    };
    for l in &wn.verb.lemmas {
        if pol.has_past_rows(l, None) {
            an.past_with_rows += 1;
            an.past_with_choice += pol.past_choice.iter().any(|r| r.0 == l) as usize;
        } else {
            let wn_d = pol.wn_doubled(wn, l).is_some();
            an.past_wn_doubled += pol.keeps_wn_doubling(wn, l) as usize;
            an.past_l_single +=
                (wn_d && l.ends_with('l') && !pol.past_double.contains(&l.as_str())) as usize;
            an.past_double_used += pol.past_double.contains(&l.as_str()) as usize;
            an.past_single_used += pol.past_single.contains(&l.as_str()) as usize;
        }
    }
    an.problems = validate(wn, pol, &an);
    let (word, count) = &an.max_candidates;
    if *count > LEMMA_CAPACITY - 4 {
        an.problems.push(format!(
            "{word:?} has {count} lemma candidates; LEMMA_CAPACITY {LEMMA_CAPACITY} leaves room for {}",
            LEMMA_CAPACITY - 4
        ));
    }
    an
}

/// Rank `cands` by their senses as `tab`'s part of speech, most first; ties
/// keep the order they came in.
fn rank_by_pos_senses(tab: &PosTables, mut cands: Vec<String>) -> Vec<String> {
    cands.sort_by_key(|c| std::cmp::Reverse(tab.senses_of(c)));
    cands
}

/// The noun readings of `w` the lemmatizer would offer: lemmas of listed
/// forms, an irregular plural's singular, a singular choice, the noun the
/// checked rules reach, and the word itself when it is a known noun or name.
fn noun_candidates(
    wn: &Wordnet,
    pol: &Policy,
    noun_forms: &BTreeMap<&str, BTreeSet<&str>>,
    w: &str,
) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    if let Some(lemmas) = noun_forms.get(w) {
        out.extend(lemmas.iter().map(|l| l.to_string()));
    }
    out.extend(
        pol.irregular
            .iter()
            .filter(|(_, p)| *p == w)
            .map(|(s, _)| s.to_string()),
    );
    out.extend(
        pol.singular_choice
            .iter()
            .filter(|(k, v)| *k == w && (*v != w || wn.is_known(w)))
            .map(|(_, v)| v.to_string()),
    );
    // The runtime's gate: a word WordNet lists only as another part of speech
    // reduces by rule only to the noun it is the plural of ("alas" is not the
    // plural of "ala"), and only by the first checked rule.
    let man_regular = |x: &str| pol.man_regular.contains(&x);
    if wn.others.contains(w) && !wn.is_known(w) {
        out.extend(
            checked_singular(w, |c| wn.is_noun(c), man_regular)
                .filter(|noun| pol.runtime_plural(wn, noun) == w),
        );
    } else {
        let men = w.ends_with("men");
        out.extend(
            singular_candidates(w)
                .into_iter()
                .filter(|c| wn.is_noun(c) && !(men && man_regular(c))),
        );
    }
    if wn.is_known(w) {
        out.insert(w.to_string());
    }
    out
}

/// The L1 and L2 entries, and the largest candidate count across the four
/// parts of speech.
fn analyze_lemmas(
    wn: &Wordnet,
    pol: &Policy,
    noun_forms: &BTreeMap<&str, BTreeSet<&str>>,
) -> (Vec<LemmaEntry>, Vec<LemmaEntry>, (String, usize)) {
    let (mut l1, mut l2) = (Vec::new(), Vec::new());
    let indexes: Vec<PosIndex> = LEMMA_POS
        .iter()
        .map(|&p| PosIndex::new(wn, pol, p))
        .collect();
    let mut everything: BTreeSet<String> = wn.nouns.iter().chain(&wn.names).cloned().collect();
    everything.extend(noun_forms.keys().map(|f| f.to_string()));
    for ix in &indexes {
        let universe = ix.universe();
        for w in &universe {
            let cands = ix.candidates(w);
            if cands.len() < 2 {
                continue;
            }
            let strong = cands.iter().any(|(_, src)| *src != Src::Rule);
            let candidates: Vec<String> = cands.into_iter().map(|(c, _)| c).collect();
            let suggestion = rank_by_pos_senses(ix.tab, candidates.clone()).swap_remove(0);
            let entry = LemmaEntry {
                pos: ix.pos,
                input: w.clone(),
                classified: pol.lemma_choice(w, ix.pos),
                candidates,
                suggestion,
            };
            if strong { &mut l1 } else { &mut l2 }.push(entry);
        }
        everything.extend(universe);
    }
    let mut max = (String::new(), 0);
    for w in &everything {
        let count = noun_candidates(wn, pol, noun_forms, w).len()
            + indexes
                .iter()
                .map(|ix| ix.candidates(w).len())
                .sum::<usize>();
        if count > max.1 {
            max = (w.clone(), count);
        }
    }
    (l1, l2, max)
}

/// The WordNet verb forms `(lemma, form)` that the runtime could not read
/// without a `VERB_PARTS` row. A form is explained by a row, an `-ing`
/// ending (present participle), the runtime third person singular, or an
/// `-ed` ending of a lemma with no past rows (past and past participle).
/// Forms equal to their lemma, and pairs `LEMMA_EXCLUDED` drops, need nothing.
fn unclassified_verb_parts(wn: &Wordnet, pol: &Policy) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = wn
        .verb
        .forms
        .iter()
        .filter(|(form, lemma)| {
            !(form == lemma
                || pol.lemma_excluded(form, PartOfSpeech::Verb, lemma)
                || pol.verb_part(lemma, form).is_some()
                || form.ends_with("ing")
                || *form == pol.runtime_third_person(lemma)
                || pol.third_person.contains(&(lemma.as_str(), form.as_str()))
                || (form.ends_with("ed") && !pol.has_past_rows(lemma, None)))
        })
        .map(|(form, lemma)| (lemma.clone(), form.clone()))
        .collect();
    out.sort();
    out
}

/// Lemmas with past rows that offer more than one form in the past or the
/// participle slot and have no PAST_CHOICE row, sorted by lemma.
fn unclassified_past_choice(wn: &Wordnet, pol: &Policy) -> Vec<(String, Vec<String>, Vec<String>)> {
    let own = |rows: Vec<&str>| rows.into_iter().map(String::from).collect::<Vec<_>>();
    wn.verb
        .lemmas
        .iter()
        .filter(|l| {
            pol.has_past_rows(l, None) && !pol.past_choice.iter().any(|r| r.0 == l.as_str())
        })
        .map(|l| {
            (
                l.clone(),
                own(pol.slot_rows(l, VerbForm::Past)),
                own(pol.slot_rows(l, VerbForm::PastParticiple)),
            )
        })
        .filter(|(_, p, pp)| p.len() > 1 || pp.len() > 1)
        .collect()
}

/// Every answer a SINGULAR_CHOICE for `input` may name: lemmas of WordNet
/// forms spelled `input` (after exclusions) and nouns the checked rules reach.
fn singular_targets(wn: &Wordnet, pol: &Policy, input: &str) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = wn
        .forms
        .iter()
        .filter(|(f, l)| f == input && !pol.excluded.contains(&(l.as_str(), f.as_str())))
        .map(|(_, l)| l.clone())
        .collect();
    out.extend(
        crate::rules::singular_candidates(input)
            .into_iter()
            .filter(|c| wn.is_noun(c)),
    );
    out
}

/// Why `word` cannot be a policy output, or `None`: it must be non-empty and
/// made of lower-case ASCII letters, apostrophes and hyphens only (so no
/// digits, whitespace or capitals).
fn bad_shape(word: &str) -> Option<&'static str> {
    if word.is_empty() {
        Some("empty")
    } else if !word
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b == b'\'' || b == b'-')
    {
        Some("not made of lower-case letters, apostrophes and hyphens")
    } else {
        None
    }
}

/// Whether an IRREGULAR plural is a real word: either a WordNet word (noun,
/// name or other-part-of-speech lemma), or a compound of a WordNet irregular
/// form. The compound case is `singular` = P + lemma and `plural` = P + form
/// for a WordNet (form, lemma) pair, with a non-empty prefix P once any
/// trailing hyphen is dropped (schoolchild / schoolchildren via child /
/// children).
fn irregular_plural_is_word(wn: &Wordnet, pol: &Policy, singular: &str, plural: &str) -> bool {
    if wn.is_known(plural) || wn.others.contains(plural) {
        return true;
    }
    wn.forms.iter().any(|(form, lemma)| {
        !pol.excluded.contains(&(lemma.as_str(), form.as_str()))
            && singular
                .strip_suffix(lemma.as_str())
                .zip(plural.strip_suffix(form.as_str()))
                .is_some_and(|(p, q)| p == q && !p.trim_end_matches('-').is_empty())
    })
}

/// Whether dropping `(lemma, plural)` from PLURAL_CHOICE leaves the runtime
/// plural unchanged: WordNet's surviving forms for the lemma are exactly
/// `plural`. A lone doubled-consonant form (bus, busses) is kept: class D
/// requires the policy to acknowledge it.
fn plural_choice_redundant(wn: &Wordnet, pol: &Policy, lemma: &str, plural: &str) -> bool {
    let forms: BTreeSet<&str> = wn
        .forms
        .iter()
        .filter(|(f, l)| l == lemma && !pol.excluded.contains(&(l.as_str(), f.as_str())))
        .map(|(f, _)| f.as_str())
        .collect();
    let doubling = lemma
        .chars()
        .last()
        .is_some_and(|ch| plural == format!("{lemma}{ch}es"));
    forms.len() == 1 && forms.contains(plural) && !doubling
}

/// Invalid, stale, or malformed policy entries.
fn validate(wn: &Wordnet, pol: &Policy, an: &Analysis) -> Vec<String> {
    let mut out = Vec::new();
    let sorted = |name: &str, ok: bool, out: &mut Vec<String>| {
        if !ok {
            out.push(format!(
                "{name}: not sorted by first element, or duplicate key"
            ));
        }
    };
    sorted(
        "INVARIANT",
        is_sorted_unique(pol.invariant.iter()),
        &mut out,
    );
    sorted(
        "IRREGULAR",
        is_sorted_unique(pol.irregular.iter().map(|p| p.0)),
        &mut out,
    );
    sorted(
        "SINGULAR_CHOICE",
        is_sorted_unique(pol.singular_choice.iter().map(|p| p.0)),
        &mut out,
    );
    sorted(
        "PLURAL_CHOICE",
        is_sorted_unique(pol.plural_choice.iter().map(|p| p.0)),
        &mut out,
    );
    sorted(
        "EXCLUDED_FORMS",
        is_sorted_unique(pol.excluded.iter()),
        &mut out,
    );

    sorted(
        "LEMMA_CHOICE",
        is_sorted_unique(pol.lemma_choice.iter().map(|r| (r.0, r.1))),
        &mut out,
    );
    sorted(
        "LEMMA_EXCLUDED",
        is_sorted_unique(pol.lemma_excluded.iter()),
        &mut out,
    );

    sorted(
        "MAN_REGULAR",
        is_sorted_unique(pol.man_regular.iter()),
        &mut out,
    );
    sorted(
        "CH_REGULAR",
        is_sorted_unique(pol.ch_regular.iter()),
        &mut out,
    );
    sorted(
        "S_REGULAR",
        is_sorted_unique(pol.s_regular.iter()),
        &mut out,
    );
    let has_form = |lemma: &str| wn.forms.iter().any(|(_, l)| l == lemma);

    for w in pol.invariant {
        if !wn.is_noun(w) {
            out.push(format!("INVARIANT {w:?}: not a lower-case WordNet noun"));
        }
    }
    for (s, p) in pol.irregular {
        if let Some(why) = bad_shape(p) {
            out.push(format!("IRREGULAR ({s:?}, {p:?}): plural is {why}"));
        } else {
            if p == s {
                out.push(format!(
                    "IRREGULAR ({s:?}, {p:?}): plural equals the singular; use INVARIANT"
                ));
            }
            if p.as_bytes()[0] != s.as_bytes()[0] {
                out.push(format!(
                    "IRREGULAR ({s:?}, {p:?}): plural does not start with the singular's letter"
                ));
            }
            if let Some((_, other)) = wn.forms.iter().find(|(f, l)| {
                f == p && l != s && !pol.excluded.contains(&(l.as_str(), f.as_str()))
            }) {
                out.push(format!(
                    "IRREGULAR ({s:?}, {p:?}): plural is a WordNet form of a different lemma, {other:?}"
                ));
            }
            if !irregular_plural_is_word(wn, pol, s, p) {
                out.push(format!(
                    "IRREGULAR ({s:?}, {p:?}): plural is not a WordNet word or a compound of a WordNet irregular form"
                ));
            }
        }
        if !wn.is_noun(s) {
            out.push(format!(
                "IRREGULAR ({s:?}, {p:?}): singular is not a lower-case WordNet noun"
            ));
        }
        if has_form(s) {
            out.push(format!(
                "IRREGULAR ({s:?}, {p:?}): stale, WordNet lists a form for {s:?}; use PLURAL_CHOICE"
            ));
        } else if pol.rule_plural(wn, s) == *p
            && checked_singular(p, |w| wn.is_noun(w), |w| pol.man_regular.contains(&w)).as_deref()
                == Some(*s)
        {
            out.push(format!(
                "IRREGULAR ({s:?}, {p:?}): redundant, the rules already give both directions"
            ));
        }
    }
    let singular_inputs: BTreeSet<&str> = an
        .b1
        .iter()
        .chain(&an.b2)
        .chain(&an.c)
        .map(|e| e.input.as_str())
        .collect();
    // A SINGULAR_CHOICE is not checked for redundancy: classes B1, B2 and C
    // demand an acknowledgement even where resolution already gives the same
    // answer, and an entry with no live ambiguity is reported stale below.
    for (input, output) in pol.singular_choice {
        if let Some(why) = bad_shape(output) {
            out.push(format!(
                "SINGULAR_CHOICE ({input:?}, {output:?}): output is {why}"
            ));
        }
        if !singular_inputs.contains(input) {
            out.push(format!(
                "SINGULAR_CHOICE ({input:?}, {output:?}): stale, no live ambiguity"
            ));
        }
        if input != output && !singular_targets(wn, pol, input).contains(*output) {
            out.push(format!(
                "SINGULAR_CHOICE ({input:?}, {output:?}): invalid, output is neither the input \
                 nor a candidate lemma"
            ));
        }
    }
    for (lemma, plural) in pol.plural_choice {
        if let Some(why) = bad_shape(plural) {
            out.push(format!(
                "PLURAL_CHOICE ({lemma:?}, {plural:?}): plural is {why}"
            ));
        }
        if !has_form(lemma) {
            out.push(format!(
                "PLURAL_CHOICE ({lemma:?}, {plural:?}): stale, WordNet lists no form for {lemma:?}"
            ));
            continue;
        }
        if plural_choice_redundant(wn, pol, lemma, plural) {
            out.push(format!(
                "PLURAL_CHOICE ({lemma:?}, {plural:?}): redundant, resolution gives the same \
                 answer without it"
            ));
        }
        let is_form = wn.forms.contains(&(plural.to_string(), lemma.to_string()));
        if !is_form && pol.rule_plural(wn, lemma) != *plural {
            out.push(format!(
                "PLURAL_CHOICE ({lemma:?}, {plural:?}): invalid, neither a WordNet form nor the \
                 rule plural"
            ));
        }
    }
    for w in pol.man_regular {
        if !(wn.is_noun(w) && w.ends_with("man")) {
            out.push(format!(
                "MAN_REGULAR {w:?}: not a lower-case WordNet noun ending in \"man\""
            ));
        }
    }
    for w in pol.ch_regular {
        if !(wn.is_noun(w) && w.ends_with("ch")) {
            out.push(format!(
                "CH_REGULAR {w:?}: not a lower-case WordNet noun ending in \"ch\""
            ));
        } else if has_form(w) || pol.settles_plural(w) {
            out.push(format!(
                "CH_REGULAR {w:?}: stale, a WordNet form or another list settles the plural"
            ));
        }
    }
    for w in pol.s_regular {
        if !(wn.is_noun(w) && has_plural_shape(w)) {
            out.push(format!(
                "S_REGULAR {w:?}: not a lower-case WordNet noun of the plural shape"
            ));
        } else if pol.singular_choice(w) {
            out.push(format!(
                "S_REGULAR {w:?}: conflicts with SINGULAR_CHOICE, which settles the singular"
            ));
        } else if !pol.keeps_noun(wn, w) {
            out.push(format!(
                "S_REGULAR {w:?}: stale, singularize reduces it, so pluralize never reaches it"
            ));
        } else if pol.has_listed_form(wn, w) || pol.settles_plural(w) {
            out.push(format!(
                "S_REGULAR {w:?}: stale, a WordNet form or another list settles the plural"
            ));
        }
    }
    for (lemma, form) in pol.excluded {
        if !wn.forms.contains(&(form.to_string(), lemma.to_string())) {
            out.push(format!(
                "EXCLUDED_FORMS ({lemma:?}, {form:?}): stale, not a WordNet form"
            ));
        }
    }
    for (form, pos, lemma) in pol.lemma_choice {
        let name = format!("LEMMA_CHOICE ({form:?}, {pos:?}, {lemma:?})");
        if *pos == PartOfSpeech::Noun {
            out.push(format!("{name}: nouns are settled by the noun lists"));
            continue;
        }
        for (what, word) in [("form", form), ("lemma", lemma)] {
            if let Some(why) = bad_shape(word) {
                out.push(format!("{name}: {what} is {why}"));
            }
        }
        let live = an
            .l1
            .iter()
            .map(|e| (e, false))
            .chain(an.l2.iter().map(|e| (e, true)))
            .find(|(e, _)| e.input == *form && e.pos == *pos);
        let Some((entry, rules_only)) = live else {
            out.push(format!("{name}: stale, no live ambiguity"));
            continue;
        };
        if !entry.candidates.iter().any(|c| c == lemma) {
            out.push(format!(
                "{name}: invalid, lemma is not among the candidates {:?}",
                entry.candidates
            ));
        } else if rules_only && entry.candidates[0] == *lemma {
            out.push(format!(
                "{name}: redundant, the default order already puts it first"
            ));
        }
    }
    for (form, pos, lemma) in pol.lemma_excluded {
        let name = format!("LEMMA_EXCLUDED ({form:?}, {pos:?}, {lemma:?})");
        if *pos == PartOfSpeech::Noun {
            out.push(format!("{name}: nouns use EXCLUDED_FORMS"));
            continue;
        }
        if !wn
            .of(*pos)
            .forms
            .contains(&(form.to_string(), lemma.to_string()))
        {
            out.push(format!("{name}: stale, not a WordNet form"));
        }
    }
    for (name, list) in [("MODALS", pol.modals), ("O_ES", pol.o_es), ("O_S", pol.o_s)] {
        for w in list.windows(2).filter(|w| w[0] >= w[1]) {
            out.push(format!(
                "{name} {:?}: not sorted, or duplicate entry after {:?}",
                w[1], w[0]
            ));
        }
        for w in list {
            // Most modals (must, should, may) are not WordNet verbs, so a modal
            // need only be lower case; O_ES and O_S classify WordNet verbs.
            if w.to_lowercase() != *w {
                out.push(format!("{name} {w:?}: not lower case"));
            } else if name != "MODALS" && !wn.verb.lemmas.contains(*w) {
                out.push(format!("{name} {w:?}: not a lower-case WordNet verb lemma"));
            }
            if name != "MODALS" && !ends_consonant_o(w) {
                out.push(format!("{name} {w:?}: not a consonant + o verb"));
            }
        }
    }
    for w in pol.o_es {
        if pol.o_s.contains(w) {
            out.push(format!("O_ES {w:?}: also in O_S"));
        }
    }
    for lemma in &wn.verb.lemmas {
        if ends_consonant_o(lemma)
            && !pol.o_es.contains(&lemma.as_str())
            && !pol.o_s.contains(&lemma.as_str())
        {
            out.push(format!(
                "O_ES / O_S {lemma:?}: unclassified consonant + o verb"
            ));
        }
    }
    for w in pol.third_person.windows(2).filter(|w| w[0].0 >= w[1].0) {
        out.push(format!(
            "THIRD_PERSON {:?}: not sorted by verb, or duplicate verb after {:?}",
            w[1], w[0]
        ));
    }
    for (verb, form) in pol.third_person {
        let name = format!("THIRD_PERSON ({verb:?}, {form:?})");
        if !wn.verb.lemmas.contains(*verb) || verb.to_lowercase() != *verb {
            out.push(format!("{name}: not a lower-case WordNet verb lemma"));
        }
        // A spelling WordNet lacks is allowed only when VERB_EXTRA_FORMS
        // lists the same pair as a third person singular ("logs-in").
        let extra = pol.verb_extra_forms.iter().any(|&(f, l, forms)| {
            f == *form && l == *verb && forms == VerbForms::THIRD_PERSON_SINGULAR
        });
        if !extra
            && !wn
                .verb
                .forms
                .contains(&(form.to_string(), verb.to_string()))
        {
            out.push(format!(
                "{name}: neither a WordNet verb form nor a third person VERB_EXTRA_FORMS row"
            ));
        }
    }
    for w in pol
        .third_person_excluded
        .windows(2)
        .filter(|w| w[0] >= w[1])
    {
        out.push(format!(
            "THIRD_PERSON_EXCLUDED {:?}: not sorted, or duplicate entry after {:?}",
            w[1], w[0]
        ));
    }
    for (form, lemma) in pol.third_person_excluded {
        if !wn
            .verb
            .forms
            .contains(&(form.to_string(), lemma.to_string()))
        {
            out.push(format!(
                "THIRD_PERSON_EXCLUDED ({form:?}, {lemma:?}): stale, not a WordNet verb form"
            ));
        }
    }
    for (form, lemma) in &wn.verb.forms {
        if form.ends_with('s')
            && *form != pol.runtime_third_person(lemma)
            && !pol.third_person.contains(&(lemma.as_str(), form.as_str()))
            && !pol
                .third_person_excluded
                .contains(&(form.as_str(), lemma.as_str()))
        {
            out.push(format!("THIRD_PERSON / THIRD_PERSON_EXCLUDED ({form:?}, {lemma:?}): unclassified WordNet verb form"));
        }
    }
    validate_verb_parts(wn, pol, &mut out);
    validate_past(wn, pol, &mut out);
    out
}

/// Whether the verb suffix rules lead from `form` back to `lemma` (walked to
/// walk), without consulting WordNet's forms.
fn is_rule_spelling(form: &str, lemma: &str) -> bool {
    let mut hit = false;
    verb_stems(form, &mut |stem| hit |= stem == lemma);
    hit
}

/// Problems with `VERB_PARTS` and `VERB_EXTRA_FORMS` rows.
fn validate_verb_parts(wn: &Wordnet, pol: &Policy, out: &mut Vec<String>) {
    for w in pol
        .verb_parts
        .windows(2)
        .filter(|w| (w[0].0, w[0].1) >= (w[1].0, w[1].1))
    {
        out.push(format!(
            "VERB_PARTS {:?}: not sorted by (lemma, form), or duplicate pair after {:?}",
            w[1], w[0]
        ));
    }
    for w in pol
        .verb_extra_forms
        .windows(2)
        .filter(|w| (w[0].0, w[0].1) >= (w[1].0, w[1].1))
    {
        out.push(format!(
            "VERB_EXTRA_FORMS {:?}: not sorted by (form, lemma), or duplicate pair after {:?}",
            w[1], w[0]
        ));
    }
    let verbs = PosIndex::new(wn, pol, PartOfSpeech::Verb);
    // Checks both tables share; `name` leads each problem.
    let common = |name: &str, lemma: &str, form: &str, forms: VerbForms, out: &mut Vec<String>| {
        if lemma.to_lowercase() != lemma || form.to_lowercase() != form {
            out.push(format!("{name}: not lower case"));
        } else if !wn.verb.lemmas.contains(lemma) {
            out.push(format!("{name}: not a lower-case WordNet verb lemma"));
        }
        if forms.is_empty() {
            out.push(format!("{name}: no forms"));
        }
    };
    for &(lemma, form, forms) in pol.verb_parts {
        let name = format!("VERB_PARTS ({lemma:?}, {form:?}, {forms:?})");
        common(&name, lemma, form, forms, out);
        if !verbs.reaches(form, lemma) {
            out.push(format!(
                "{name}: form is neither the lemma, a WordNet form of it, nor a rule spelling of \
                 it; use VERB_EXTRA_FORMS"
            ));
        }
        if pol
            .verb_extra_forms
            .iter()
            .any(|&(f, l, _)| f == form && l == lemma)
        {
            out.push(format!("{name}: also in VERB_EXTRA_FORMS"));
        }
        let blocked = pol.has_past_rows(lemma, Some(form));
        let shape = pol.shape_forms(lemma, form, blocked);
        // A lemma's only past row still matters when its form is no rule
        // spelling of the lemma (bled, fed, led): it blocks the regular
        // spelling (bleeded) that the -ed rule would otherwise read.
        let past = forms.contains(VerbForm::Past) || forms.contains(VerbForm::PastParticiple);
        let blocks_regular = !blocked && past && !is_rule_spelling(form, lemma);
        if forms == shape && !blocks_regular {
            out.push(format!(
                "{name}: redundant, the shape rules give the same forms without it"
            ));
        }
    }
    for &(form, lemma, forms) in pol.verb_extra_forms {
        let name = format!("VERB_EXTRA_FORMS ({form:?}, {lemma:?}, {forms:?})");
        common(&name, lemma, form, forms, out);
        if let Some(why) = bad_shape(form) {
            out.push(format!("{name}: form is {why}"));
        }
        if form == lemma
            || wn
                .verb
                .forms
                .contains(&(form.to_string(), lemma.to_string()))
            || verbs.reaches(form, lemma)
        {
            out.push(format!(
                "{name}: the lemma, a WordNet form or a rule spelling; belongs in VERB_PARTS"
            ));
        }
    }
}

/// Problems with the past tense tables and their completeness.
fn validate_past(wn: &Wordnet, pol: &Policy, out: &mut Vec<String>) {
    let is_verb = |w: &str| w.to_lowercase() == w && wn.verb.lemmas.contains(w);
    let barred = |w: &str| pol.modals.contains(&w) || pol.past_defective.contains(&w);
    for w in pol.past_choice.windows(2).filter(|w| w[0].0 >= w[1].0) {
        out.push(format!(
            "PAST_CHOICE {:?}: not sorted by lemma, or duplicate lemma after {:?}",
            w[1], w[0]
        ));
    }
    for &(lemma, past, part) in pol.past_choice {
        let name = format!("PAST_CHOICE ({lemma:?}, {past:?}, {part:?})");
        if !is_verb(lemma) {
            out.push(format!("{name}: not a lower-case WordNet verb lemma"));
        }
        if barred(lemma) {
            out.push(format!("{name}: a modal or PAST_DEFECTIVE verb"));
        }
        if pol.has_past_rows(lemma, None) {
            let pasts = pol.slot_rows(lemma, VerbForm::Past);
            let parts = pol.slot_rows(lemma, VerbForm::PastParticiple);
            if !pasts.contains(&past) || !parts.contains(&part) {
                out.push(format!(
                    "{name}: past/participle is not a VERB_PARTS or VERB_EXTRA_FORMS row of that slot"
                ));
            }
            if pasts.len() <= 1 && parts.len() <= 1 {
                out.push(format!(
                    "{name}: redundant, the lemma has one form per slot"
                ));
            }
        } else {
            for form in [past, part] {
                if !form.ends_with("ed") || !is_rule_spelling(form, lemma) {
                    out.push(format!(
                        "{name}: {form:?} is not a rule spelling of the lemma"
                    ));
                }
                // A verb table row would decide the form's reading instead.
                if pol.verb_part(lemma, form).is_some()
                    || pol
                        .verb_extra_forms
                        .iter()
                        .any(|&(f, l, _)| f == form && l == lemma)
                {
                    out.push(format!(
                        "{name}: {form:?} has a verb table row, which decides its reading"
                    ));
                }
            }
            let regular = regular_past(lemma, pol.doubles(wn, lemma));
            if past == regular && part == regular {
                out.push(format!("{name}: redundant, the regular past is the same"));
            }
        }
    }
    for (name, list) in [
        ("PAST_DOUBLE", pol.past_double),
        ("PAST_SINGLE", pol.past_single),
        ("PAST_DEFECTIVE", pol.past_defective),
    ] {
        for w in list.windows(2).filter(|w| w[0] >= w[1]) {
            out.push(format!(
                "{name} {:?}: not sorted, or duplicate entry after {:?}",
                w[1], w[0]
            ));
        }
        for &l in list {
            if !is_verb(l) {
                out.push(format!("{name} {l:?}: not a lower-case WordNet verb lemma"));
            }
            if pol.has_past_rows(l, None) {
                out.push(format!("{name} {l:?}: the lemma has past rows"));
            }
            if name != "PAST_DEFECTIVE" && barred(l) {
                out.push(format!("{name} {l:?}: a modal or PAST_DEFECTIVE verb"));
            }
            if name == "PAST_DEFECTIVE" && pol.modals.contains(&l) {
                out.push(format!("{name} {l:?}: a modal"));
            }
        }
    }
    let verbs = PosIndex::new(wn, pol, PartOfSpeech::Verb);
    for &l in pol.past_double {
        if pol.past_single.contains(&l) {
            out.push(format!("PAST_DOUBLE {l:?}: also in PAST_SINGLE"));
        }
        if !l.chars().last().is_some_and(past_double_cons) {
            out.push(format!(
                "PAST_DOUBLE {l:?}: does not end in a consonant other than w, x, y"
            ));
        }
        if pol.keeps_wn_doubling(wn, l) {
            out.push(format!(
                "PAST_DOUBLE {l:?}: redundant, WordNet's doubled row already says it"
            ));
        }
        // The runtime's past must read back as a past of the lemma.
        let doubled = regular_past(l, true);
        if l.chars().last().is_some_and(past_double_cons) && !verbs.reaches(&doubled, l) {
            out.push(format!(
                "PAST_DOUBLE {l:?}: no rule leads {doubled:?} back to the lemma; list it in VERB_EXTRA_FORMS"
            ));
        }
    }
    for &l in pol.past_single {
        if pol.wn_doubled(wn, l).is_none() {
            out.push(format!(
                "PAST_SINGLE {l:?}: stale, WordNet lists no doubled past"
            ));
        }
        if l.ends_with('l') {
            out.push(format!(
                "PAST_SINGLE {l:?}: redundant, the -l rule already writes it single"
            ));
        }
    }
    for w in pol.past_variants.windows(2).filter(|w| w[0] >= w[1]) {
        out.push(format!(
            "PAST_VARIANTS {:?}: not sorted by (form, lemma), or duplicate entry after {:?}",
            w[1], w[0]
        ));
    }
    for &(form, lemma) in pol.past_variants {
        let name = format!("PAST_VARIANTS ({form:?}, {lemma:?})");
        if !wn
            .verb
            .forms
            .contains(&(form.to_string(), lemma.to_string()))
        {
            out.push(format!("{name}: stale, not a WordNet verb form"));
            continue;
        }
        // The runtime lists variants only for a verb without past rows, where
        // an -ed form reads back as its past.
        if !form.ends_with("ed")
            || form == lemma
            || pol.verb_part(lemma, form).is_some()
            || pol
                .verb_extra_forms
                .iter()
                .any(|&(f, l, _)| f == form && l == lemma)
            || pol.has_past_rows(lemma, None)
            || pol.modals.contains(&lemma)
            || pol.past_defective.contains(&lemma)
        {
            out.push(format!(
                "{name}: not an -ed form of a verb without past rows, modal or PAST_DEFECTIVE entry, or a verb table row decides its reading"
            ));
            continue;
        }
        let (past, part) = pol.runtime_past(wn, lemma);
        if form == past || form == part || pol.british_doubling(wn, lemma).as_deref() == Some(form)
        {
            out.push(format!(
                "{name}: redundant, the canonical past or its British doubling"
            ));
        }
    }
    for lemma in &wn.verb.lemmas {
        if !pol.has_past_rows(lemma, None) {
            continue;
        }
        if pol.slot_rows(lemma, VerbForm::Past).is_empty() {
            out.push(format!(
                "VERB_PARTS/VERB_EXTRA_FORMS {lemma:?}: no past row"
            ));
        }
        if pol.slot_rows(lemma, VerbForm::PastParticiple).is_empty() {
            out.push(format!(
                "VERB_PARTS/VERB_EXTRA_FORMS {lemma:?}: no past participle row"
            ));
        }
    }
    for (form, lemma) in &wn.verb.forms {
        if !form.ends_with("ed") || form == lemma || pol.has_past_rows(lemma, None) || barred(lemma)
        {
            continue;
        }
        let (past, part) = pol.runtime_past(wn, lemma);
        if *form != past
            && *form != part
            && pol.british_doubling(wn, lemma).as_deref() != Some(form.as_str())
            && !pol.past_variants.contains(&(form.as_str(), lemma.as_str()))
        {
            out.push(format!(
                "PAST_VARIANTS ({form:?}, {lemma:?}): unclassified WordNet -ed form (canonical past is {past:?})"
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wordnet() -> Wordnet {
        let mut wn = Wordnet::default();
        for n in [
            "cookie", "cooky", "bus", "leaf", "leave", "man", "men", "cry",
        ] {
            wn.nouns.insert(n.into());
            wn.senses.insert(n.into(), 1);
        }
        wn.senses.insert("cookie".into(), 3);
        for (f, l) in [
            ("leaves", "leaf"),
            ("leaves", "leave"),
            ("men", "man"),
            ("busses", "bus"),
            ("buses", "bus"),
            ("crying", "cry"),
            ("cries", "cry"),
        ] {
            wn.forms.insert((f.into(), l.into()));
        }
        wn
    }

    fn no_policy() -> Policy<'static> {
        Policy {
            invariant: &[],
            irregular: &[],
            singular_choice: &[],
            plural_choice: &[],
            excluded: &[],
            man_regular: &[],
            ch_regular: &[],
            s_regular: &[],
            lemma_choice: &[],
            lemma_excluded: &[],
            modals: &[],
            third_person: &[],
            o_es: &[],
            o_s: &[],
            third_person_excluded: &[],
            verb_parts: &[],
            verb_extra_forms: &[],
            past_choice: &[],
            past_double: &[],
            past_single: &[],
            past_defective: &[],
            past_variants: &[],
        }
    }

    #[test]
    fn classifies_small_wordnet() {
        let wn = wordnet();
        let an = analyze(&wn, &no_policy());
        // cookies reaches cookie and cooky; cookie wins on senses.
        let cookies = an.b1.iter().find(|e| e.input == "cookies").unwrap();
        assert_eq!(cookies.options, ["cookie", "cooky"]);
        let leaves = an.b2.iter().find(|e| e.input == "leaves").unwrap();
        assert_eq!(leaves.options, ["leave", "leaf"]);
        assert_eq!(an.c.len(), 1);
        assert_eq!(an.c[0].input, "men");
        // bus has buses and busses; cry has crying and cries.
        assert!(an.d.iter().any(|e| e.input == "bus"));
        assert!(an.d.iter().any(|e| e.input == "cry"));
        assert!(an.d_doubling.is_empty());
    }

    #[test]
    fn policy_settles_and_flags_stale() {
        let wn = wordnet();
        let pol = Policy {
            singular_choice: &[("leaves", "leaf"), ("zzz", "zzz")],
            excluded: &[("cry", "crying")],
            ..no_policy()
        };
        let an = analyze(&wn, &pol);
        assert!(
            an.b2
                .iter()
                .find(|e| e.input == "leaves")
                .unwrap()
                .classified
        );
        assert!(!an.d.iter().any(|e| e.input == "cry"));
        assert!(an.problems.iter().any(|p| p.contains("\"zzz\"")));
    }

    fn problems(wn: &Wordnet, pol: &Policy) -> Vec<String> {
        analyze(wn, pol).problems
    }

    #[test]
    fn class_d_definition() {
        let mut wn = wordnet();
        for n in ["gas", "quiz", "forceps", "genus"] {
            wn.nouns.insert(n.into());
        }
        for (f, l) in [
            ("gasses", "gas"),
            ("gas", "gas"),
            ("quizzes", "quiz"),
            ("forceps", "forceps"),
            ("genera", "genus"),
        ] {
            wn.forms.insert((f.into(), l.into()));
        }
        let an = analyze(&wn, &no_policy());
        let d = |l: &str| an.d.iter().any(|e| e.input == l);
        // (a) two forms, a self-form counting as one.
        assert!(d("gas") && d("bus"));
        // (b) the only form is the doubled plural.
        assert!(d("quiz"));
        assert_eq!(an.d_doubling, ["quiz"]);
        // A lone self-form is not ambiguous; nor is a lone irregular form.
        assert!(!d("forceps") && !d("genus") && !d("man"));
        // Settled by PLURAL_CHOICE, IRREGULAR or INVARIANT.
        let pol = Policy {
            plural_choice: &[("bus", "buses")],
            irregular: &[("gas", "gases")],
            invariant: &["quiz"],
            ..no_policy()
        };
        let an = analyze(&wn, &pol);
        for l in ["bus", "gas", "quiz"] {
            assert!(an.d.iter().find(|e| e.input == l).unwrap().classified);
        }
    }

    #[test]
    fn validates_singular_choice_output() {
        let wn = wordnet();
        let ok = Policy {
            singular_choice: &[("cookies", "cookie"), ("leaves", "leaves")],
            ..no_policy()
        };
        assert!(problems(&wn, &ok).is_empty(), "{:?}", problems(&wn, &ok));
        let bad = Policy {
            singular_choice: &[("cookies", "man")],
            ..no_policy()
        };
        assert!(problems(&wn, &bad).iter().any(|p| p.contains("invalid")));
    }

    #[test]
    fn validates_plural_choice_output() {
        let wn = wordnet();
        for plural in ["buses", "busses"] {
            let pol = Policy {
                plural_choice: &[("bus", plural)],
                ..no_policy()
            };
            assert!(problems(&wn, &pol).is_empty(), "{plural}");
        }
        let bad = Policy {
            plural_choice: &[("bus", "bi")],
            ..no_policy()
        };
        assert!(problems(&wn, &bad).iter().any(|p| p.contains("invalid")));
    }

    #[test]
    fn plural_choice_needs_a_wordnet_form_and_man_regular_a_noun() {
        let wn = wordnet();
        // A preference over WordNet's form is valid, with the rule plural.
        let ok = Policy {
            plural_choice: &[("leaf", "leafs")],
            ..no_policy()
        };
        assert!(problems(&wn, &ok).is_empty());
        // A lemma without any WordNet form is stale.
        let stale = Policy {
            plural_choice: &[("cry", "cries"), ("man", "mans"), ("cookie", "cookies")],
            ..no_policy()
        };
        assert!(problems(&wn, &stale)
            .iter()
            .any(|p| p.contains("\"cookie\"") && p.contains("stale")));
        let bad = Policy {
            man_regular: &["man", "cry", "shaman"],
            ..no_policy()
        };
        let p = problems(&wn, &bad);
        assert!(p.iter().any(|x| x.contains("MAN_REGULAR \"cry\"")));
        assert!(p.iter().any(|x| x.contains("MAN_REGULAR \"shaman\"")));
        assert!(!p.iter().any(|x| x.contains("MAN_REGULAR \"man\"")));
    }

    #[test]
    fn s_regular_needs_a_plural_shaped_noun_without_a_form() {
        let mut wn = wordnet();
        for n in ["lens", "thanks", "bus", "mice"] {
            wn.nouns.insert(n.into());
        }
        wn.forms.insert(("lenses".into(), "lens".into()));
        let pol = Policy {
            s_regular: &["bus", "lens", "mice", "thanks"],
            ..no_policy()
        };
        let p = problems(&wn, &pol);
        // A vowel before the s is not the plural shape; "mice" is no s-word.
        assert!(p.iter().any(|x| x.contains("S_REGULAR \"bus\": not")));
        assert!(p.iter().any(|x| x.contains("S_REGULAR \"mice\": not")));
        // A WordNet form already settles "lens"; "thanks" has none.
        assert!(p.iter().any(|x| x.contains("S_REGULAR \"lens\": stale")));
        assert!(!p.iter().any(|x| x.contains("S_REGULAR \"thanks\"")));
        // A SINGULAR_CHOICE may not also claim the word.
        let mut wn2 = wordnet();
        wn2.nouns.insert("auspices".into());
        let clash = Policy {
            s_regular: &["auspices"],
            singular_choice: &[("auspices", "auspices")],
            ..no_policy()
        };
        let p = problems(&wn2, &clash);
        assert!(p
            .iter()
            .any(|x| x.contains("S_REGULAR \"auspices\": conflicts")));
        // An entry singularize reduces ("glasses" to "glass") is stale.
        let mut wn3 = wordnet();
        for n in ["glass", "glasses"] {
            wn3.nouns.insert(n.into());
        }
        let reduced = Policy {
            s_regular: &["glasses"],
            ..no_policy()
        };
        let p = problems(&wn3, &reduced);
        assert!(p
            .iter()
            .any(|x| x.contains("S_REGULAR \"glasses\": stale, singularize")));
        // Without the entry, "thanks" is a plural-only noun.
        let an = analyze(&wn, &no_policy());
        assert_eq!(an.plural_only, ["thanks"]);
    }

    #[test]
    fn redundant_choices_are_rejected() {
        let mut wn = wordnet();
        wn.nouns.insert("mouse".into());
        wn.forms.insert(("mice".into(), "mouse".into()));
        let red = |pol: Policy, needle: &str| {
            let p = problems(&wn, &pol);
            assert!(
                p.iter()
                    .any(|x| x.contains("redundant") && x.contains(needle)),
                "{needle}: {p:?}"
            );
        };
        red(
            Policy {
                plural_choice: &[("mouse", "mice")],
                ..no_policy()
            },
            "PLURAL_CHOICE",
        );
        // A real choice among several forms is not redundant.
        let ok = Policy {
            plural_choice: &[("bus", "buses")],
            ..no_policy()
        };
        assert!(!problems(&wn, &ok).iter().any(|x| x.contains("redundant")));
        let ok = Policy {
            singular_choice: &[("leaves", "leaf")],
            ..no_policy()
        };
        assert!(!problems(&wn, &ok).iter().any(|x| x.contains("redundant")));
    }

    #[test]
    fn irregular_must_have_no_wordnet_form() {
        let wn = wordnet();
        let pol = Policy {
            irregular: &[("leaf", "leafs")],
            ..no_policy()
        };
        assert!(problems(&wn, &pol)
            .iter()
            .any(|p| p.contains("IRREGULAR") && p.contains("use PLURAL_CHOICE")));
    }

    #[test]
    fn validates_invariant_irregular_and_excluded() {
        let wn = wordnet();
        let pol = Policy {
            invariant: &["Zed", "zzz"],
            irregular: &[("man", "men"), ("zzz", "zzzs")],
            excluded: &[("cry", "crying"), ("cry", "weeping")],
            ..no_policy()
        };
        let p = problems(&wn, &pol);
        let has = |s: &str| p.iter().any(|x| x.contains(s));
        assert!(has("INVARIANT \"Zed\""));
        assert!(has("INVARIANT \"zzz\""));
        assert!(has("IRREGULAR (\"man\", \"men\"): stale"));
        assert!(has("IRREGULAR (\"zzz\", \"zzzs\"): singular"));
        assert!(has("EXCLUDED_FORMS (\"cry\", \"weeping\")"));
        assert!(!has("EXCLUDED_FORMS (\"cry\", \"crying\")"));
    }

    #[test]
    fn irregular_plural_is_validated() {
        let mut wn = wordnet();
        wn.nouns.insert("person".into());
        wn.nouns.insert("people".into());
        wn.forms.insert(("cats".into(), "cat".into()));
        let bad = |s: &'static str, p: &'static str, needle: &str| {
            let irregular = [(s, p)];
            let pol = Policy {
                irregular: &irregular,
                ..no_policy()
            };
            let found = problems(&wn, &pol);
            assert!(
                found.iter().any(|x| x.contains(needle)),
                "({s}, {p}): {found:?}"
            );
        };
        bad("person", "p3ople", "not made of");
        bad("person", "People", "not made of");
        bad("person", "peo ple", "not made of");
        bad("person", "", "empty");
        bad("person", "person", "equals the singular");
        bad("person", "human", "start with");
        bad("person", "cats", "different lemma");
        let ok = [("person", "people")];
        let pol = Policy {
            irregular: &ok,
            ..no_policy()
        };
        assert!(problems(&wn, &pol).is_empty());
    }

    #[test]
    fn irregular_plural_must_be_a_word_or_compound() {
        let mut wn = wordnet();
        wn.nouns.insert("person".into());
        wn.nouns.insert("people".into());
        wn.nouns.insert("schoolchild".into());
        wn.forms.insert(("children".into(), "child".into()));
        wn.others.insert("sunnys".into());
        let check = |s: &'static str, p: &'static str| {
            let irregular = [(s, p)];
            let pol = Policy {
                irregular: &irregular,
                ..no_policy()
            };
            problems(&wn, &pol)
                .iter()
                .any(|x| x.contains("not a WordNet word or a compound"))
        };
        // A plural that is not a word is rejected.
        assert!(check("person", "peopla"));
        // A WordNet noun is accepted.
        assert!(!check("person", "people"));
        // An other-part-of-speech lemma is accepted.
        assert!(!check("person", "sunnys"));
        // A compound of a WordNet irregular form is accepted.
        assert!(!check("schoolchild", "schoolchildren"));
        // A compound with a wrong form is rejected, and so is an empty prefix.
        assert!(check("schoolchild", "schoolchilden"));
        assert!(check("child", "children"));
    }

    #[test]
    fn choice_outputs_are_shape_checked() {
        let wn = wordnet();
        let sing = Policy {
            singular_choice: &[("leaves", "le4f")],
            ..no_policy()
        };
        assert!(problems(&wn, &sing)
            .iter()
            .any(|p| p.contains("SINGULAR_CHOICE") && p.contains("not made of")));
        let plur = Policy {
            plural_choice: &[("bus", "bu ses")],
            ..no_policy()
        };
        assert!(problems(&wn, &plur)
            .iter()
            .any(|p| p.contains("PLURAL_CHOICE") && p.contains("not made of")));
    }

    #[test]
    fn invariant_entry_is_not_stale_when_unambiguous() {
        let wn = wordnet();
        let pol = Policy {
            invariant: &["bus"],
            ..no_policy()
        };
        assert!(problems(&wn, &pol).is_empty());
    }

    #[test]
    fn requires_sorted_unique_keys() {
        let wn = wordnet();
        let pol = Policy {
            invariant: &["man", "cry"],
            irregular: &[("man", "men"), ("man", "mans")],
            singular_choice: &[("b", "b"), ("a", "a")],
            plural_choice: &[("bus", "buses"), ("bus", "busses")],
            excluded: &[("cry", "cryings"), ("cry", "crying")],
            man_regular: &["shaman", "human"],
            ch_regular: &["stomach", "monarch"],
            s_regular: &["yes", "lens"],
            lemma_choice: &[
                ("b", PartOfSpeech::Verb, "b"),
                ("a", PartOfSpeech::Verb, "a"),
            ],
            lemma_excluded: &[
                ("b", PartOfSpeech::Verb, "b"),
                ("a", PartOfSpeech::Verb, "a"),
            ],
            ..no_policy()
        };
        let p = problems(&wn, &pol);
        for list in [
            "INVARIANT",
            "IRREGULAR",
            "SINGULAR_CHOICE",
            "PLURAL_CHOICE",
            "EXCLUDED_FORMS",
            "MAN_REGULAR",
            "CH_REGULAR",
            "S_REGULAR",
            "LEMMA_CHOICE",
            "LEMMA_EXCLUDED",
        ] {
            assert!(
                p.iter()
                    .any(|x| x.starts_with(list) && x.contains("not sorted")),
                "{list}"
            );
        }
    }

    fn lemma_wordnet() -> Wordnet {
        let mut wn = wordnet();
        for v in ["find", "found", "make", "hate", "hat", "stop"] {
            wn.verb.lemmas.insert(v.into());
            wn.verb.senses.insert(v.into(), 1);
        }
        wn.verb.senses.insert("find".into(), 5);
        for (f, l) in [("found", "find"), ("made", "make")] {
            wn.verb.forms.insert((f.into(), l.into()));
        }
        for a in ["late", "later"] {
            wn.adjective.lemmas.insert(a.into());
        }
        wn.adjective.forms.insert(("later".into(), "late".into()));
        wn
    }

    const VERB: PartOfSpeech = PartOfSpeech::Verb;

    #[test]
    fn classifies_lemma_ambiguities() {
        let an = analyze(&lemma_wordnet(), &no_policy());
        // a listed form competing with the word itself: refused until classified
        let found = an.l1.iter().find(|e| e.input == "found").unwrap();
        assert_eq!(found.candidates, ["find", "found"]);
        assert_eq!(found.suggestion, "find");
        assert_eq!(found.pos, VERB);
        assert!(!found.classified);
        // a rule reading against the word itself, as an adjective
        let later = an.l1.iter().find(|e| e.input == "later").unwrap();
        assert_eq!(later.candidates, ["late", "later"]);
        assert_eq!(later.pos, PartOfSpeech::Adjective);
        // rules only: reported, not refused
        let hated = an.l2.iter().find(|e| e.input == "hated").unwrap();
        assert_eq!(hated.candidates, ["hate", "hat"]);
        assert!(an.l1.iter().all(|e| e.input != "hated"));
        // one listed form alone is no ambiguity
        assert!(an.l1.iter().chain(&an.l2).all(|e| e.input != "made"));
        assert!(an.problems.is_empty(), "{:?}", an.problems);
        assert!(an.max_candidates.1 <= LEMMA_CAPACITY - 4);
    }

    #[test]
    fn lemma_choice_classifies_and_flags_stale_invalid_and_redundant() {
        let wn = lemma_wordnet();
        let ok = Policy {
            lemma_choice: &[
                ("found", VERB, "find"),
                ("hated", VERB, "hat"),
                ("later", PartOfSpeech::Adjective, "late"),
            ],
            ..no_policy()
        };
        let an = analyze(&wn, &ok);
        assert!(an.problems.is_empty(), "{:?}", an.problems);
        assert!(an.l1.iter().all(|e| e.classified));
        assert!(
            an.l2
                .iter()
                .find(|e| e.input == "hated")
                .unwrap()
                .classified
        );
        let has = |pol: Policy, needle: &str| {
            let p = problems(&wn, &pol);
            assert!(p.iter().any(|x| x.contains(needle)), "{needle}: {p:?}");
        };
        has(
            Policy {
                lemma_choice: &[("zzz", VERB, "zzz")],
                ..no_policy()
            },
            "stale",
        );
        // the live ambiguity is for the verb, not the adverb
        has(
            Policy {
                lemma_choice: &[("found", PartOfSpeech::Adverb, "find")],
                ..no_policy()
            },
            "stale",
        );
        has(
            Policy {
                lemma_choice: &[("found", VERB, "make")],
                ..no_policy()
            },
            "invalid",
        );
        // an L2 row equal to the default first candidate is redundant ...
        has(
            Policy {
                lemma_choice: &[("hated", VERB, "hate")],
                ..no_policy()
            },
            "redundant",
        );
        // ... an L1 row is not: it acknowledges the ambiguity
        let l1 = Policy {
            lemma_choice: &[("found", VERB, "find")],
            ..no_policy()
        };
        assert!(!problems(&wn, &l1).iter().any(|x| x.contains("redundant")));
        has(
            Policy {
                lemma_choice: &[("found", PartOfSpeech::Noun, "find")],
                ..no_policy()
            },
            "nouns",
        );
        has(
            Policy {
                lemma_choice: &[("found", VERB, "Find")],
                ..no_policy()
            },
            "lemma is",
        );
    }

    #[test]
    fn lemma_excluded_drops_a_listed_form_and_must_be_live() {
        let wn = lemma_wordnet();
        let pol = Policy {
            lemma_excluded: &[("found", VERB, "find")],
            ..no_policy()
        };
        let an = analyze(&wn, &pol);
        // found no longer lists find, so only the word itself remains
        assert!(an.l1.iter().all(|e| e.input != "found"));
        assert!(an.problems.is_empty(), "{:?}", an.problems);
        let stale = Policy {
            lemma_excluded: &[("founded", VERB, "find")],
            ..no_policy()
        };
        assert!(problems(&wn, &stale).iter().any(|x| x.contains("stale")));
    }

    fn verb_wordnet() -> Wordnet {
        let mut wn = Wordnet::default();
        for verb in ["be", "can", "carry", "gas", "go", "kayo", "live"] {
            wn.verb.lemmas.insert(verb.into());
        }
        wn.verb.capitalised.insert("americanize".into());
        wn
    }

    #[test]
    fn third_person_lists_require_lower_case_verb_lemmas() {
        let wn = verb_wordnet();
        let pol = Policy {
            modals: &["Must", "can", "zzz"],
            o_es: &["Go"],
            o_s: &["zzz"],
            third_person: &[("zzz", "zzzs")],
            ..no_policy()
        };
        let p = problems(&wn, &pol);
        for needle in ["MODALS \"Must\"", "O_ES \"Go\""] {
            assert!(
                p.iter()
                    .any(|x| x.contains(needle) && x.contains("not lower case")),
                "{needle}: {p:?}"
            );
        }
        for needle in ["O_S \"zzz\"", "THIRD_PERSON (\"zzz\", \"zzzs\")"] {
            assert!(
                p.iter().any(
                    |x| x.contains(needle) && x.contains("not a lower-case WordNet verb lemma")
                ),
                "{needle}: {p:?}"
            );
        }
        // A modal need not be a WordNet verb.
        assert!(!p.iter().any(|x| x.contains("MODALS \"can\"")));
        assert!(!p.iter().any(|x| x.contains("MODALS \"zzz\"")));
    }

    #[test]
    fn third_person_lists_require_sorted_unique_entries() {
        let wn = verb_wordnet();
        for duplicate in [false, true] {
            let words: &[&str] = if duplicate {
                &["go", "go"]
            } else {
                &["go", "can"]
            };
            let pairs: &[(&str, &str)] = if duplicate {
                &[("gas", "gasses"), ("gas", "gases")]
            } else {
                &[("gas", "gasses"), ("be", "is")]
            };
            let excluded: &[(&str, &str)] = if duplicate {
                &[("was", "be"), ("was", "be")]
            } else {
                &[("was", "be"), ("is", "be")]
            };
            let pol = Policy {
                modals: words,
                o_es: words,
                o_s: words,
                third_person: pairs,
                third_person_excluded: excluded,
                ..no_policy()
            };
            let p = problems(&wn, &pol);
            for list in [
                "MODALS",
                "O_ES",
                "O_S",
                "THIRD_PERSON",
                "THIRD_PERSON_EXCLUDED",
            ] {
                assert!(
                    p.iter().any(|x| x.starts_with(list)
                        && x.contains("not sorted")
                        && x.contains('"')),
                    "{list}: {p:?}"
                );
            }
        }
    }

    #[test]
    fn consonant_o_verbs_require_one_classification() {
        let wn = verb_wordnet();
        let pol = Policy {
            o_es: &["go"],
            ..no_policy()
        };
        let p = problems(&wn, &pol);
        assert!(p
            .iter()
            .any(|x| x.contains("O_ES / O_S \"kayo\"") && x.contains("unclassified")));
        let pol = Policy {
            o_es: &["go"],
            o_s: &["go", "kayo"],
            ..no_policy()
        };
        let p = problems(&wn, &pol);
        assert!(p.iter().any(|x| x.contains("O_ES \"go\": also in O_S")));
        let pol = Policy {
            o_es: &["go"],
            o_s: &["kayo"],
            ..no_policy()
        };
        assert!(problems(&wn, &pol).is_empty());
    }

    #[test]
    fn o_lists_require_consonant_o_verbs() {
        for word in ["boo", "go", "kayo", "live", "o"] {
            let mut wn = Wordnet::default();
            wn.verb.lemmas.insert(word.into());
            let words = &[word];
            for (name, pol) in [
                (
                    "O_ES",
                    Policy {
                        o_es: words,
                        ..no_policy()
                    },
                ),
                (
                    "O_S",
                    Policy {
                        o_s: words,
                        ..no_policy()
                    },
                ),
            ] {
                let p = problems(&wn, &pol);
                if matches!(word, "go" | "kayo") {
                    assert!(p.is_empty(), "{name} {word:?}: {p:?}");
                } else {
                    assert!(
                        p.iter()
                            .any(|x| x == &format!("{name} {word:?}: not a consonant + o verb")),
                        "{name} {word:?}: {p:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn verb_s_forms_must_match_the_rules_or_be_classified() {
        let mut wn = verb_wordnet();
        for (form, lemma) in [
            ("carries", "carry"),
            ("gasses", "gas"),
            ("goes", "go"),
            ("kayos", "kayo"),
            ("lives", "live"),
            ("is", "be"),
            ("was", "be"),
        ] {
            wn.verb.forms.insert((form.into(), lemma.into()));
        }
        let pol = Policy {
            modals: &["can"],
            o_es: &["go"],
            o_s: &["kayo"],
            third_person: &[("be", "is"), ("gas", "gasses")],
            third_person_excluded: &[("was", "be")],
            ..no_policy()
        };
        assert!(problems(&wn, &pol).is_empty());
        let missing = Policy {
            third_person: &[],
            third_person_excluded: &[],
            ..pol
        };
        let p = problems(&wn, &missing);
        for form in ["gasses", "is", "was"] {
            assert!(
                p.iter().any(|x| x.contains(&format!("{form:?}"))
                    && x.contains("unclassified WordNet verb form")),
                "{form}: {p:?}"
            );
        }
        let stale = Policy {
            third_person: &[("be", "iss")],
            third_person_excluded: &[("weres", "be")],
            ..pol
        };
        let p = problems(&wn, &stale);
        assert!(p
            .iter()
            .any(|x| x.contains("THIRD_PERSON (\"be\", \"iss\")")
                && x.contains("neither a WordNet verb form")));
        assert!(p.iter().any(
            |x| x.contains("THIRD_PERSON_EXCLUDED (\"weres\", \"be\")") && x.contains("stale")
        ));
        // A spelling WordNet lacks is accepted when VERB_EXTRA_FORMS lists
        // the pair as a third person singular, and only then.
        let refused = |extra: &'static [(&'static str, &'static str, VerbForms)]| {
            let listed = Policy {
                third_person: &[("be", "iss")],
                verb_extra_forms: extra,
                ..pol
            };
            problems(&wn, &listed).iter().any(|x| {
                x.contains("THIRD_PERSON (\"be\", \"iss\")")
                    && x.contains("neither a WordNet verb form")
            })
        };
        assert!(!refused(&[("iss", "be", VerbForms::THIRD_PERSON_SINGULAR)]));
        assert!(refused(&[("iss", "be", VerbForms::PAST)]));
        assert!(refused(&[("iss", "gas", VerbForms::THIRD_PERSON_SINGULAR)]));
    }

    fn parts_wordnet() -> Wordnet {
        let mut wn = Wordnet::default();
        for verb in ["be", "cut", "overeat", "show", "take", "walk"] {
            wn.verb.lemmas.insert(verb.into());
        }
        for (form, lemma) in [
            ("is", "be"),
            ("shown", "show"),
            ("taken", "take"),
            ("taking", "take"),
            ("took", "take"),
            ("walked", "walk"),
            ("walks", "walk"),
        ] {
            wn.verb.forms.insert((form.into(), lemma.into()));
        }
        wn
    }

    const PAST: VerbForms = VerbForms::PAST;
    const PART: VerbForms = VerbForms::PAST_PARTICIPLE;
    const PAST_PART: VerbForms = PAST.union(PART);
    const ZERO: VerbForms = VerbForms::BASE.union(VerbForms::PRESENT).union(PAST_PART);

    fn parts_policy() -> Policy<'static> {
        Policy {
            third_person: &[("be", "is")],
            verb_parts: &[
                ("cut", "cut", ZERO),
                ("show", "showed", PAST_PART),
                ("show", "shown", PART),
                ("take", "taken", PART),
                ("take", "took", PAST),
            ],
            verb_extra_forms: &[("overate", "overeat", PAST), ("overeaten", "overeat", PART)],
            ..no_policy()
        }
    }

    #[test]
    fn verb_parts_classify_every_irregular_wordnet_form() {
        let wn = parts_wordnet();
        let an = analyze(&wn, &parts_policy());
        assert!(an.problems.is_empty(), "{:?}", an.problems);
        // walked, walks and taking follow the shape rules; is is THIRD_PERSON.
        assert!(
            an.verb_parts_unclassified.is_empty(),
            "{:?}",
            an.verb_parts_unclassified
        );
        let bare = analyze(
            &wn,
            &Policy {
                third_person: &[("be", "is")],
                ..no_policy()
            },
        );
        assert_eq!(
            bare.verb_parts_unclassified,
            [
                ("show".to_string(), "shown".to_string()),
                ("take".to_string(), "taken".to_string()),
                ("take".to_string(), "took".to_string()),
            ]
        );
        // A past row for walk blocks the regular -ed reading of walked.
        let blocked = Policy {
            verb_parts: &[("walk", "walken", PART)],
            ..parts_policy()
        };
        let an = analyze(&wn, &blocked);
        assert!(an
            .verb_parts_unclassified
            .contains(&("walk".to_string(), "walked".to_string())));
        // LEMMA_EXCLUDED drops a form entirely.
        let excluded = Policy {
            lemma_excluded: &[("took", VERB, "take")],
            verb_parts: &[("show", "shown", PART), ("take", "taken", PART)],
            ..parts_policy()
        };
        let an = analyze(&wn, &excluded);
        assert!(
            an.verb_parts_unclassified.is_empty(),
            "{:?}",
            an.verb_parts_unclassified
        );
    }

    fn has_problem(wn: &Wordnet, pol: &Policy, needles: &[&str]) {
        let p = problems(wn, pol);
        assert!(
            p.iter().any(|x| needles.iter().all(|n| x.contains(n))),
            "{needles:?}: {p:?}"
        );
    }

    #[test]
    fn verb_tables_must_be_sorted_and_unique() {
        let wn = parts_wordnet();
        has_problem(
            &wn,
            &Policy {
                verb_parts: &[("take", "took", PAST), ("take", "taken", PART)],
                ..parts_policy()
            },
            &["VERB_PARTS (\"take\", \"taken\"", "not sorted"],
        );
        has_problem(
            &wn,
            &Policy {
                verb_parts: &[("take", "took", PAST), ("take", "took", PAST)],
                ..parts_policy()
            },
            &["VERB_PARTS", "duplicate"],
        );
        has_problem(
            &wn,
            &Policy {
                verb_extra_forms: &[("overeaten", "overeat", PART), ("overate", "overeat", PAST)],
                ..parts_policy()
            },
            &["VERB_EXTRA_FORMS (\"overate\"", "not sorted"],
        );
    }

    #[test]
    fn verb_table_rows_need_a_lower_case_verb_and_forms() {
        let wn = parts_wordnet();
        for (row, needle) in [
            (("zzz", "zzz", PAST), "not a lower-case WordNet verb lemma"),
            (("Take", "took", PAST), "not lower case"),
            (("take", "took", VerbForms::empty()), "no forms"),
        ] {
            has_problem(
                &wn,
                &Policy {
                    verb_parts: &[row],
                    ..parts_policy()
                },
                &["VERB_PARTS", needle],
            );
        }
        has_problem(
            &wn,
            &Policy {
                verb_extra_forms: &[("ztook", "zzz", PAST)],
                ..parts_policy()
            },
            &["VERB_EXTRA_FORMS", "not a lower-case WordNet verb lemma"],
        );
    }

    #[test]
    fn verb_parts_form_must_be_the_lemma_a_wordnet_form_or_a_rule_spelling() {
        let wn = parts_wordnet();
        // "taked" is a rule spelling of take; "tooken" is nothing WordNet knows.
        let ok = Policy {
            verb_parts: &[("take", "taked", PART)],
            ..parts_policy()
        };
        let p = problems(&wn, &ok);
        assert!(
            !p.iter().any(|x| x.contains("use VERB_EXTRA_FORMS")),
            "{p:?}"
        );
        has_problem(
            &wn,
            &Policy {
                verb_parts: &[("take", "tooken", PART)],
                ..parts_policy()
            },
            &["VERB_PARTS (\"take\", \"tooken\"", "use VERB_EXTRA_FORMS"],
        );
        // A form LEMMA_EXCLUDED drops is no longer a WordNet form of it.
        has_problem(
            &wn,
            &Policy {
                lemma_excluded: &[("took", VERB, "take")],
                ..parts_policy()
            },
            &["VERB_PARTS (\"take\", \"took\"", "use VERB_EXTRA_FORMS"],
        );
    }

    #[test]
    fn verb_extra_forms_must_be_forms_wordnet_and_the_rules_miss() {
        let wn = parts_wordnet();
        for row in [
            ("took", "take", PAST),
            ("take", "take", VerbForms::BASE),
            ("taked", "take", PAST),
        ] {
            has_problem(
                &wn,
                &Policy {
                    verb_parts: &[],
                    verb_extra_forms: &[row],
                    ..parts_policy()
                },
                &[
                    &format!("VERB_EXTRA_FORMS ({:?}", row.0),
                    "belongs in VERB_PARTS",
                ],
            );
        }
        has_problem(
            &wn,
            &Policy {
                verb_extra_forms: &[("over ate", "overeat", PAST)],
                ..parts_policy()
            },
            &["VERB_EXTRA_FORMS", "form is not made of"],
        );
    }

    #[test]
    fn a_pair_belongs_to_one_verb_table() {
        let wn = parts_wordnet();
        has_problem(
            &wn,
            &Policy {
                verb_extra_forms: &[("took", "take", PAST)],
                ..parts_policy()
            },
            &["VERB_PARTS (\"take\", \"took\"", "also in VERB_EXTRA_FORMS"],
        );
    }

    #[test]
    fn redundant_verb_parts_are_rejected() {
        let wn = parts_wordnet();
        for row in [
            ("walk", "walk", VerbForms::BASE | VerbForms::PRESENT),
            ("walk", "walks", VerbForms::THIRD_PERSON_SINGULAR),
            ("walk", "walked", PAST | PART),
            ("take", "taking", VerbForms::PRESENT_PARTICIPLE),
        ] {
            let mut rows = vec![row];
            rows.extend(parts_policy().verb_parts.iter().copied());
            rows.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
            let rows: &'static [(&str, &str, VerbForms)] = rows.leak();
            has_problem(
                &wn,
                &Policy {
                    verb_parts: rows,
                    ..parts_policy()
                },
                &[
                    &format!("VERB_PARTS ({:?}, {:?}", row.0, row.1),
                    "redundant",
                ],
            );
        }
        // A regular -ed row is needed once another row blocks the rule
        // (showed beside shown), and a self row that adds forms is not
        // redundant (cut).
        let p = problems(&wn, &parts_policy());
        assert!(!p.iter().any(|x| x.contains("redundant")), "{p:?}");
    }

    #[test]
    fn a_lone_irregular_ed_row_is_not_redundant() {
        // "bled" reads as a past of bleed by the -ed rule alone, but its row
        // blocks the regular "bleeded"; a lone "walked" row blocks nothing new.
        let mut wn = parts_wordnet();
        wn.verb.lemmas.insert("bleed".into());
        wn.verb.forms.insert(("bled".into(), "bleed".into()));
        let rows: &'static [(&str, &str, VerbForms)] = vec![("bleed", "bled", PAST_PART)]
            .into_iter()
            .chain(parts_policy().verb_parts.iter().copied())
            .collect::<Vec<_>>()
            .leak();
        let p = problems(
            &wn,
            &Policy {
                verb_parts: rows,
                ..parts_policy()
            },
        );
        assert!(!p.iter().any(|x| x.contains("redundant")), "{p:?}");
    }

    #[test]
    fn extra_forms_count_towards_lemma_candidates() {
        let mut wn = parts_wordnet();
        for i in 0..LEMMA_CAPACITY {
            wn.verb
                .lemmas
                .insert(format!("lemma{}", (b'a' + i as u8) as char));
        }
        let rows: Vec<(&'static str, &'static str, VerbForms)> = wn
            .verb
            .lemmas
            .iter()
            .filter(|l| l.starts_with("lemma"))
            .map(|l| ("crowd", &*l.clone().leak(), PAST))
            .collect();
        let pol = Policy {
            verb_extra_forms: rows.leak(),
            ..parts_policy()
        };
        let an = analyze(&wn, &pol);
        assert_eq!(an.max_candidates, ("crowd".to_string(), LEMMA_CAPACITY));
        assert!(an
            .problems
            .iter()
            .any(|x| x.contains("\"crowd\"") && x.contains("LEMMA_CAPACITY")));
    }

    #[test]
    fn too_many_candidates_for_the_capacity_is_a_problem() {
        let mut wn = lemma_wordnet();
        for i in 0..LEMMA_CAPACITY {
            let lemma = format!("lemma{}", (b'a' + i as u8) as char);
            wn.verb.lemmas.insert(lemma.clone());
            wn.verb.forms.insert(("crowd".into(), lemma));
        }
        let p = problems(&wn, &no_policy());
        assert!(p
            .iter()
            .any(|x| x.contains("\"crowd\"") && x.contains("LEMMA_CAPACITY")));
    }
    fn past_wordnet() -> Wordnet {
        let mut wn = Wordnet::default();
        for verb in [
            "stop", "visit", "cancel", "control", "panic", "hang", "be", "beware", "flambe",
            "worship", "chivy", "walk", "blog", "zinc",
        ] {
            wn.verb.lemmas.insert(verb.into());
        }
        for (form, lemma) in [
            ("stopped", "stop"),
            ("visited", "visit"),
            ("cancelled", "cancel"),
            ("canceled", "cancel"),
            ("controlled", "control"),
            ("panicked", "panic"),
            ("hung", "hang"),
            ("hanged", "hang"),
            ("worshipped", "worship"),
            ("chivvied", "chivy"),
            ("walked", "walk"),
        ] {
            wn.verb.forms.insert((form.into(), lemma.into()));
        }
        wn
    }

    fn past_policy() -> Policy<'static> {
        Policy {
            verb_parts: &[("hang", "hanged", PAST_PART), ("hang", "hung", PAST_PART)],
            past_choice: &[("hang", "hung", "hung")],
            past_single: &["worship"],
            past_defective: &["beware"],
            past_variants: &[("chivvied", "chivy")],
            ..no_policy()
        }
    }

    #[test]
    fn past_policy_clean() {
        let wn = past_wordnet();
        let an = analyze(&wn, &past_policy());
        assert!(an.problems.is_empty(), "{:?}", an.problems);
        assert!(an.past_choice_unclassified.is_empty());
        let pol = past_policy();
        assert_eq!(pol.runtime_past(&wn, "stop").0, "stopped");
        assert_eq!(pol.runtime_past(&wn, "cancel").0, "canceled");
        assert_eq!(pol.runtime_past(&wn, "worship").0, "worshiped");
        assert_eq!(pol.runtime_past(&wn, "panic").0, "panicked");
        assert_eq!(pol.runtime_past(&wn, "hang").1, "hung");
        // LEMMA_EXCLUDED drops the doubled row from the runtime tables, so
        // the model no longer doubles either.
        let excluded = Policy {
            lemma_excluded: &[("stopped", PartOfSpeech::Verb, "stop")],
            ..past_policy()
        };
        assert_eq!(excluded.runtime_past(&wn, "stop").0, "stoped");
    }

    #[test]
    fn past_choice_is_required_and_checked() {
        let wn = past_wordnet();
        let an = analyze(
            &wn,
            &Policy {
                past_choice: &[],
                ..past_policy()
            },
        );
        assert_eq!(
            an.past_choice_unclassified,
            [(
                "hang".to_string(),
                vec!["hanged".to_string(), "hung".to_string()],
                vec!["hanged".to_string(), "hung".to_string()]
            )]
        );
        has_problem(
            &wn,
            &Policy {
                past_choice: &[("hang", "hanged", "hunged")],
                ..past_policy()
            },
            &["PAST_CHOICE", "not a VERB_PARTS or VERB_EXTRA_FORMS row"],
        );
        has_problem(
            &wn,
            &Policy {
                verb_parts: &[("hang", "hung", PAST_PART)],
                ..past_policy()
            },
            &["PAST_CHOICE", "redundant"],
        );
        has_problem(
            &wn,
            &Policy {
                past_choice: &[("hang", "hung", "hung"), ("flambe", "flambed", "flambed")],
                ..past_policy()
            },
            &["PAST_CHOICE", "flambe", "not sorted"],
        );
        has_problem(
            &wn,
            &Policy {
                past_choice: &[("hang", "hung", "hung"), ("walk", "walked", "walked")],
                ..past_policy()
            },
            &["PAST_CHOICE", "walk", "redundant"],
        );
        has_problem(
            &wn,
            &Policy {
                past_choice: &[("beware", "bewared", "bewared"), ("hang", "hung", "hung")],
                ..past_policy()
            },
            &["PAST_CHOICE", "beware", "PAST_DEFECTIVE"],
        );
        // A rule-spelling choice for a lemma without past rows is accepted.
        let ok = problems(
            &wn,
            &Policy {
                past_choice: &[("hang", "hung", "hung"), ("walk", "walkd", "walked")],
                ..past_policy()
            },
        );
        assert!(ok.iter().any(|p| p.contains("walkd")), "{ok:?}");
        // A verb table row for a chosen form would decide its reading.
        has_problem(
            &wn,
            &Policy {
                verb_parts: &[
                    ("flambe", "flambeed", VerbForms::PRESENT_PARTICIPLE),
                    ("hang", "hanged", PAST_PART),
                    ("hang", "hung", PAST_PART),
                ],
                past_choice: &[("flambe", "flambeed", "flambeed"), ("hang", "hung", "hung")],
                ..past_policy()
            },
            &["PAST_CHOICE", "flambeed", "verb table row"],
        );
    }

    #[test]
    fn past_double_and_single_are_checked() {
        let wn = past_wordnet();
        // stop is doubled by WordNet already.
        has_problem(
            &wn,
            &Policy {
                past_double: &["stop"],
                ..past_policy()
            },
            &["PAST_DOUBLE", "stop", "redundant"],
        );
        has_problem(
            &wn,
            &Policy {
                past_double: &["flambe"],
                ..past_policy()
            },
            &["PAST_DOUBLE", "flambe", "consonant"],
        );
        has_problem(
            &wn,
            &Policy {
                past_double: &["walk", "visit"],
                ..past_policy()
            },
            &["PAST_DOUBLE", "not sorted"],
        );
        // blog has no WordNet -ed row, so PAST_DOUBLE settles it.
        let ok = Policy {
            past_double: &["blog"],
            ..past_policy()
        };
        assert!(problems(&wn, &ok).is_empty(), "{:?}", problems(&wn, &ok));
        assert_eq!(ok.runtime_past(&wn, "blog").0, "blogged");
        // No rule leads "zincked" back to zinc: it belongs in VERB_EXTRA_FORMS.
        has_problem(
            &wn,
            &Policy {
                past_double: &["zinc"],
                ..past_policy()
            },
            &["PAST_DOUBLE", "\"zincked\"", "VERB_EXTRA_FORMS"],
        );
        // WordNet's single "visited" contradicts a PAST_DOUBLE entry for visit.
        has_problem(
            &wn,
            &Policy {
                past_double: &["visit"],
                ..past_policy()
            },
            &["PAST_VARIANTS", "\"visited\"", "unclassified"],
        );
        has_problem(
            &wn,
            &Policy {
                past_single: &["visit", "worship"],
                ..past_policy()
            },
            &["PAST_SINGLE", "visit", "stale"],
        );
        has_problem(
            &wn,
            &Policy {
                past_single: &["cancel", "worship"],
                ..past_policy()
            },
            &["PAST_SINGLE", "cancel", "redundant"],
        );
    }

    #[test]
    fn past_variants_are_audited() {
        let wn = past_wordnet();
        has_problem(
            &wn,
            &Policy {
                past_variants: &[],
                ..past_policy()
            },
            &["PAST_VARIANTS", "chivvied", "unclassified"],
        );
        has_problem(
            &wn,
            &Policy {
                past_variants: &[("chivvied", "chivy"), ("zzed", "chivy")],
                ..past_policy()
            },
            &["PAST_VARIANTS", "zzed", "stale"],
        );
        has_problem(
            &wn,
            &Policy {
                past_variants: &[("chivvied", "chivy"), ("walked", "walk")],
                ..past_policy()
            },
            &["PAST_VARIANTS", "walked", "redundant"],
        );
        // A variant must be an -ed form of a verb without past rows: hang's
        // rows already list its forms, and "-ing" is no past.
        has_problem(
            &wn,
            &Policy {
                past_variants: &[("chivvied", "chivy"), ("hung", "hang")],
                ..past_policy()
            },
            &["PAST_VARIANTS", "hung", "not an -ed form"],
        );
        let mut ing = past_wordnet();
        ing.verb.forms.insert(("stopping".into(), "stop".into()));
        has_problem(
            &ing,
            &Policy {
                past_variants: &[("chivvied", "chivy"), ("stopping", "stop")],
                ..past_policy()
            },
            &["PAST_VARIANTS", "stopping", "not an -ed form"],
        );
        // A verb table row would decide the variant's reading instead.
        has_problem(
            &wn,
            &Policy {
                verb_parts: &[
                    ("chivy", "chivvied", VerbForms::PRESENT_PARTICIPLE),
                    ("hang", "hanged", PAST_PART),
                    ("hang", "hung", PAST_PART),
                ],
                ..past_policy()
            },
            &["PAST_VARIANTS", "chivvied", "verb table row"],
        );
        // A form equal to its lemma reads as the base, not a past.
        let mut seed = past_wordnet();
        seed.verb.lemmas.insert("seed".into());
        seed.verb.forms.insert(("seed".into(), "seed".into()));
        has_problem(
            &seed,
            &Policy {
                past_variants: &[("chivvied", "chivy"), ("seed", "seed")],
                ..past_policy()
            },
            &["PAST_VARIANTS", "\"seed\"", "not an -ed form"],
        );
    }

    #[test]
    fn participle_without_past_is_a_problem() {
        let wn = past_wordnet();
        has_problem(
            &wn,
            &Policy {
                verb_extra_forms: &[("walken", "walk", PART)],
                ..past_policy()
            },
            &["\"walk\"", "no past row"],
        );
    }
}
