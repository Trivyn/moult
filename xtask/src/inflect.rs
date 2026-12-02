//! `cargo xtask inflect`: words on stdin, one per line; TSV on stdout. Feeds the
//! NLTK differential in `tools/nltk-diff/`.
//!
//! - default: `word`, `singular`, `plural`, `is_noun`; with `--guess` the
//!   inflector enables `guess_unknown`.
//! - `--lemma`: `word`, `verb`, `adjective`, the `lemmatize` results.
//! - `--lemma-candidates`: `word`, then the comma-separated candidate lemmas of
//!   the word as a verb and as an adjective, in order.
//! - `--verb-readings`: `word`, then its verb readings as `lemma:form+form`
//!   joined by `;`, in candidate order; the forms are `base`, `present`,
//!   `3sg`, `past`, `pastpart` and `prespart`.
//! - `--past`: `word`, `past_tense`, `past_participle`, then the
//!   `past_tense_forms` and `past_participle_forms` joined by `|`, in order.

use moult::PartOfSpeech::{Adjective, Verb};
use moult::VerbForm;
use std::io::{BufRead, BufWriter, Write};

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Noun { guess: bool },
    Lemma,
    LemmaCandidates,
    VerbReadings,
    Past,
}

pub fn run(mode: Mode) -> Result<(), String> {
    let guess = matches!(mode, Mode::Noun { guess: true });
    let inflector = moult::Inflector::builder()
        .guess_unknown(guess)
        .build()
        .map_err(|e| e.to_string())?;
    let stdin = std::io::stdin();
    let mut out = BufWriter::new(std::io::stdout().lock());
    let candidates = |w: &str, pos| {
        inflector
            .lemmas_for(w, pos)
            .map(|l| l.text)
            .collect::<Vec<_>>()
            .join(",")
    };
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let w = line.trim_end_matches('\r');
        if w.is_empty() {
            continue;
        }
        let res = match mode {
            Mode::Noun { .. } => writeln!(
                out,
                "{w}\t{}\t{}\t{}",
                inflector.singularize(w),
                inflector.pluralize(w),
                inflector.is_noun(w)
            ),
            Mode::Lemma => writeln!(
                out,
                "{w}\t{}\t{}",
                inflector.lemmatize(w, Verb),
                inflector.lemmatize(w, Adjective)
            ),
            Mode::VerbReadings => writeln!(out, "{w}\t{}", verb_readings(&inflector, w)),
            Mode::Past => writeln!(
                out,
                "{w}\t{}\t{}\t{}\t{}",
                inflector.past_tense(w),
                inflector.past_participle(w),
                inflector.past_tense_forms(w).collect::<Vec<_>>().join("|"),
                inflector
                    .past_participle_forms(w)
                    .collect::<Vec<_>>()
                    .join("|")
            ),
            Mode::LemmaCandidates => writeln!(
                out,
                "{w}\t{}\t{}",
                candidates(w, Verb),
                candidates(w, Adjective)
            ),
        };
        res.map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())
}

/// The readings of `w` as `lemma:form+form`, joined by `;`.
fn verb_readings(inflector: &moult::Inflector, w: &str) -> String {
    inflector
        .verb_readings(w)
        .map(|r| {
            let forms: Vec<&str> = r.forms.iter().map(form_name).collect();
            format!("{}:{}", r.lemma, forms.join("+"))
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn form_name(form: VerbForm) -> &'static str {
    match form {
        VerbForm::Base => "base",
        VerbForm::Present => "present",
        VerbForm::ThirdPersonSingular => "3sg",
        VerbForm::Past => "past",
        VerbForm::PastParticiple => "pastpart",
        VerbForm::PresentParticiple => "prespart",
        _ => "unknown",
    }
}
