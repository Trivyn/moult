//! `cargo xtask gen-data`: render the committed word tables from the parsed
//! release. `render` is a pure function; file IO lives in `write` / `check`.

use sha2::{Digest, Sha256};
use std::fmt::Write;
use std::fs;
use std::path::Path;

use crate::manifest::Manifest;
use crate::pos::PartOfSpeech;
use crate::senses;
use crate::wordnet::{PosTables, Wordnet, LEMMA_POS};

/// Paths of the generated files, relative to the crate root.
pub const NOUNS_PATH: &str = "src/nouns.txt";
pub const NAMES_PATH: &str = "src/names.txt";
pub const OTHERS_PATH: &str = "src/others.txt";
pub const VERBS_PATH: &str = "src/verbs.txt";
pub const ADJECTIVES_PATH: &str = "src/adjectives.txt";
pub const ADVERBS_PATH: &str = "src/adverbs.txt";
pub const VERB_NAMES_PATH: &str = "src/verb_names.txt";
pub const ADJECTIVE_NAMES_PATH: &str = "src/adjective_names.txt";
pub const ADVERB_NAMES_PATH: &str = "src/adverb_names.txt";
pub const SENSE_INDEX_PATH: &str = "src/sense_index.txt";
pub const SYNSETS_PATH: &str = "src/synsets.txt";
pub const GLOSSES_PATH: &str = "src/glosses.txt";
pub const SENSE_RELATIONS_PATH: &str = "src/sense_relations.txt";
pub const DATA_PATH: &str = "src/data.rs";

/// The fourteen generated files' contents.
pub struct Outputs {
    pub nouns: String,
    pub names: String,
    pub others: String,
    pub verbs: String,
    pub adjectives: String,
    pub adverbs: String,
    pub verb_names: String,
    pub adjective_names: String,
    pub adverb_names: String,
    pub sense_index: String,
    pub synsets: String,
    pub glosses: String,
    pub sense_relations: String,
    pub data: String,
}

impl Outputs {
    pub fn files(&self) -> [(&'static str, &str); 14] {
        [
            (NOUNS_PATH, &self.nouns),
            (NAMES_PATH, &self.names),
            (OTHERS_PATH, &self.others),
            (VERBS_PATH, &self.verbs),
            (ADJECTIVES_PATH, &self.adjectives),
            (ADVERBS_PATH, &self.adverbs),
            (VERB_NAMES_PATH, &self.verb_names),
            (ADJECTIVE_NAMES_PATH, &self.adjective_names),
            (ADVERB_NAMES_PATH, &self.adverb_names),
            (SENSE_INDEX_PATH, &self.sense_index),
            (SYNSETS_PATH, &self.synsets),
            (GLOSSES_PATH, &self.glosses),
            (SENSE_RELATIONS_PATH, &self.sense_relations),
            (DATA_PATH, &self.data),
        ]
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn word_list<'a>(words: impl Iterator<Item = &'a String>) -> String {
    let mut v: Vec<&str> = words.map(String::as_str).collect();
    v.sort_unstable();
    v.dedup();
    let mut out = String::new();
    for w in v {
        out.push_str(w);
        out.push('\n');
    }
    out
}

fn pair_table(out: &mut String, name: &str, doc: &[&str], attrs: &[&str], pairs: &[(&str, &str)]) {
    for line in doc {
        let _ = writeln!(out, "/// {line}");
    }
    for attr in attrs {
        let _ = writeln!(out, "{attr}");
    }
    let _ = writeln!(out, "pub(crate) static {name}: &[(&str, &str)] = &[");
    for (a, b) in pairs {
        let _ = writeln!(out, "    ({a:?}, {b:?}),");
    }
    out.push_str("];\n");
}

/// The `(form, lemma)` pairs of a part of speech without the excluded ones,
/// byte-sorted.
fn lemma_forms<'a>(
    tab: &'a PosTables,
    pos: PartOfSpeech,
    excluded: &[(&str, PartOfSpeech, &str)],
) -> Vec<(&'a str, &'a str)> {
    let mut v: Vec<(&str, &str)> = tab
        .forms
        .iter()
        .filter(|(f, l)| !excluded.contains(&(f.as_str(), pos, l.as_str())))
        .map(|(f, l)| (f.as_str(), l.as_str()))
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// Render the word lists, the sense tables and `data.rs`. Pure and
/// deterministic: the result depends only on the set of extracted words, the
/// entries and synsets, the manifest and the excluded lemma forms. Refuses
/// when the sense tables cannot hold an entry or a synset.
pub fn render(
    manifest: &Manifest,
    wn: &Wordnet,
    lemma_excluded: &[(&str, PartOfSpeech, &str)],
) -> Result<Outputs, String> {
    let senses::SenseTables {
        index: sense_index,
        synsets,
        glosses,
        relations: sense_relations,
        ..
    } = senses::build(wn).map_err(|e| format!("refusing to generate the sense tables: {e}"))?;
    let nouns = word_list(wn.nouns.iter());
    let names = word_list(wn.names.iter());
    let others = word_list(wn.others.iter());
    let verbs = word_list(wn.verb.lemmas.iter());
    let adjectives = word_list(wn.adjective.lemmas.iter());
    let adverbs = word_list(wn.adverb.lemmas.iter());
    let verb_names = word_list(wn.verb.capitalised.iter());
    let adjective_names = word_list(wn.adjective.capitalised.iter());
    let adverb_names = word_list(wn.adverb.capitalised.iter());
    let [verb_forms, adjective_forms, adverb_forms] =
        LEMMA_POS.map(|p| lemma_forms(wn.of(p), p, lemma_excluded));

    // Single-token pairs only, byte-sorted by (form, lemma).
    let mut f2l: Vec<(&str, &str)> = wn
        .forms
        .iter()
        .filter(|(f, l)| !f.contains(char::is_whitespace) && !l.contains(char::is_whitespace))
        .map(|(f, l)| (f.as_str(), l.as_str()))
        .collect();
    f2l.sort_unstable();
    f2l.dedup();
    // Indices into `f2l`, ordered by (lemma, form).
    assert!(
        f2l.len() <= usize::from(u16::MAX) + 1,
        "FORM_TO_LEMMA has {} rows; LEMMA_TO_PLURAL indices no longer fit u16",
        f2l.len()
    );
    let mut l2p: Vec<u16> = (0..f2l.len()).map(|i| i as u16).collect();
    l2p.sort_unstable_by_key(|&i| {
        let (form, lemma) = f2l[usize::from(i)];
        (lemma, form)
    });

    let n_nouns = nouns.lines().count();
    let n_names = names.lines().count();
    let n_others = others.lines().count();
    let n_verbs = verbs.lines().count();
    let n_adjectives = adjectives.lines().count();
    let n_adverbs = adverbs.lines().count();
    let n_verb_names = verb_names.lines().count();
    let n_adjective_names = adjective_names.lines().count();
    let n_adverb_names = adverb_names.lines().count();

    let mut d = String::new();
    let _ = writeln!(
        d,
        "//! @generated by `cargo xtask gen-data` -- do not edit.
//!
//! The word and sense tables, derived from {name} {edition} (licence {licence}; see
//! `LICENSE-DATA`).
//!
//! - source url:     <{url}>
//! - source sha256:  {sha}
//! - nouns.txt sha256: {nouns_sha}
//! - names.txt sha256: {names_sha}
//! - others.txt sha256: {others_sha}
//! - verbs.txt sha256: {verbs_sha}
//! - adjectives.txt sha256: {adjectives_sha}
//! - adverbs.txt sha256: {adverbs_sha}
//! - verb_names.txt sha256: {verb_names_sha}
//! - adjective_names.txt sha256: {adjective_names_sha}
//! - adverb_names.txt sha256: {adverb_names_sha}
//! - sense_index.txt sha256: {sense_index_sha}
//! - synsets.txt sha256: {synsets_sha}
//! - glosses.txt sha256: {glosses_sha}
//! - sense_relations.txt sha256: {sense_relations_sha}
//!
//! Counts:
//!
//! - NOUNS: {n_nouns}
//! - NAMES: {n_names}
//! - OTHERS: {n_others}
//! - FORM_TO_LEMMA: {n_f2l}
//! - LEMMA_TO_PLURAL: {n_l2p} (indices into FORM_TO_LEMMA)
//! - VERBS: {n_verbs}
//! - ADJECTIVES: {n_adjectives}
//! - ADVERBS: {n_adverbs}
//! - VERB_NAMES: {n_verb_names}
//! - ADJECTIVE_NAMES: {n_adjective_names}
//! - ADVERB_NAMES: {n_adverb_names}
//! - VERB_FORMS: {n_vf}
//! - ADJECTIVE_FORMS: {n_af}
//! - ADVERB_FORMS: {n_rf}
//! - SENSE_INDEX: {n_sense_index}
//! - SYNSETS: {n_synsets}
//! - GLOSSES: {n_glosses}
//! - SENSE_RELATIONS: {n_sense_relations}
//!
//! Mechanical transforms, and no others:
//!
//! - NOUNS, NAMES and FORM_TO_LEMMA come from noun entries only; lemmas and
//!   forms are lower-cased
//! - lemmas containing a space are dropped (SENSE_INDEX and SYNSETS, below,
//!   keep them)
//! - single-token noun lemmas written only with capitals go to NAMES
//! - single-token lemmas of parts of speech other than noun (verb, adjective,
//!   adjective satellite, adverb) that end in `s`, and are in neither NOUNS
//!   nor NAMES, are lower-cased and go to OTHERS
//! - noun forms are kept as (form, lemma) pairs, unfiltered
//! - VERBS, ADJECTIVES and ADVERBS are the single-token lemmas of verb
//!   entries, of adjective and adjective satellite entries, and of adverb
//!   entries that are written entirely in lower case
//! - VERB_NAMES, ADJECTIVE_NAMES and ADVERB_NAMES are the lower-cased
//!   single-token lemmas of those parts of speech that WordNet writes only
//!   with capitals, and not also in lower case in the same part of speech
//! - VERB_FORMS, ADJECTIVE_FORMS and ADVERB_FORMS are the lower-cased,
//!   single-token (form, lemma) pairs of the entries kept in VERBS,
//!   ADJECTIVES, ADVERBS and the matching NAMES list; the only pairs removed
//!   are the policy's LEMMA_EXCLUDED rows
//! - SENSE_INDEX has one line for every lemma of any part of speech,
//!   lower-cased, spaces kept: the lemma, a tab, and the synset ids of its
//!   senses separated by spaces; entries that share a lower-cased lemma are
//!   merged, nouns first, then verbs, adjectives (satellites included) and
//!   adverbs, and within a part of speech the entry written exactly as the
//!   line's lemma first, then the others by byte order; each entry's senses
//!   keep WordNet's order, a synset id already on the line is not repeated,
//!   and ids are written without their `oewn-` prefix
//! - SYNSETS has one line for every synset: its id without the `oewn-`
//!   prefix, a tab, and its member lemmas exactly as WordNet writes them, in
//!   the order of `members`, separated by `|`; a repeated spelling is dropped
//! - GLOSSES has one line for every synset: its id without the `oewn-`
//!   prefix, a tab, and the text of its first definition, unchanged
//! - SENSE_RELATIONS has one line for every synset that has a similar,
//!   hypernym, hyponym or also-see relation: its id without the `oewn-`
//!   prefix, a tab, and one link per relation separated by spaces; a link is
//!   `&` (similar), `@` (hypernym), `~` (hyponym) or `^` (also see) followed
//!   by the target synset's id without the prefix; the links come similar
//!   first, then hypernym, hyponym and also-see, and within a kind in
//!   WordNet's order; the release's other relation types are left out, and a
//!   type the generator does not list stops it
//! - duplicates are removed (a repeated relation link stops the generator
//!   instead) and every table is sorted by byte order (the sense tables by
//!   the bytes of the text before the tab)",
        name = manifest.name,
        edition = manifest.edition,
        licence = manifest.license,
        url = manifest.url,
        sha = manifest.sha256,
        nouns_sha = sha256_hex(nouns.as_bytes()),
        names_sha = sha256_hex(names.as_bytes()),
        others_sha = sha256_hex(others.as_bytes()),
        verbs_sha = sha256_hex(verbs.as_bytes()),
        adjectives_sha = sha256_hex(adjectives.as_bytes()),
        adverbs_sha = sha256_hex(adverbs.as_bytes()),
        verb_names_sha = sha256_hex(verb_names.as_bytes()),
        adjective_names_sha = sha256_hex(adjective_names.as_bytes()),
        adverb_names_sha = sha256_hex(adverb_names.as_bytes()),
        sense_index_sha = sha256_hex(sense_index.as_bytes()),
        synsets_sha = sha256_hex(synsets.as_bytes()),
        glosses_sha = sha256_hex(glosses.as_bytes()),
        sense_relations_sha = sha256_hex(sense_relations.as_bytes()),
        n_sense_index = sense_index.lines().count(),
        n_synsets = synsets.lines().count(),
        n_glosses = glosses.lines().count(),
        n_sense_relations = sense_relations.lines().count(),
        n_vf = verb_forms.len(),
        n_af = adjective_forms.len(),
        n_rf = adverb_forms.len(),
        n_f2l = f2l.len(),
        n_l2p = l2p.len(),
    );
    d.push('\n');
    d.push_str(
        "/// Every noun lemma written in lower case, one per line, `\\n`-terminated,\n\
         /// sorted by byte order (`nouns.txt`).\n\
         pub(crate) static NOUNS: &str = include_str!(\"nouns.txt\");\n\n\
         /// Known words that WordNet writes only with capitals, lower-cased, one per\n\
         /// line, sorted by byte order (`names.txt`). Never a rule target.\n\
         pub(crate) static NAMES: &str = include_str!(\"names.txt\");\n\n\
         /// Words that WordNet lists only under parts of speech other than\n\
         /// noun (verb, adjective, adverb) and that end in `s`, lower-cased, one per line,\n\
         /// sorted by byte order (`others.txt`). They are known words but not\n\
         /// nouns: the unknown-word fallback never applies to them.\n\
         pub(crate) static OTHERS: &str = include_str!(\"others.txt\");\n\n\
         /// Every verb lemma written in lower case, one per line, `\\n`-terminated,\n\
         /// sorted by byte order (`verbs.txt`).\n\
         pub(crate) static VERBS: &str = include_str!(\"verbs.txt\");\n\n\
         /// Every adjective lemma (satellites included) written in lower case, one per\n\
         /// line, sorted by byte order (`adjectives.txt`).\n\
         pub(crate) static ADJECTIVES: &str = include_str!(\"adjectives.txt\");\n\n\
         /// Every adverb lemma written in lower case, one per line, sorted by byte\n\
         /// order (`adverbs.txt`).\n\
         pub(crate) static ADVERBS: &str = include_str!(\"adverbs.txt\");\n\n\
         /// Verb lemmas that WordNet writes only with capitals, lower-cased, one per\n\
         /// line, sorted by byte order (`verb_names.txt`). Known words, never a rule\n\
         /// target.\n\
         pub(crate) static VERB_NAMES: &str = include_str!(\"verb_names.txt\");\n\n\
         /// The same for adjectives (`adjective_names.txt`).\n\
         pub(crate) static ADJECTIVE_NAMES: &str = include_str!(\"adjective_names.txt\");\n\n\
         /// The same for adverbs (`adverb_names.txt`).\n\
         pub(crate) static ADVERB_NAMES: &str = include_str!(\"adverb_names.txt\");\n\n\
         /// Every lemma of every part of speech, lower-cased, with the synsets of its\n\
         /// senses: one `lemma<TAB>ids` line per lemma, sorted by the lemma's bytes,\n\
         /// the ids separated by spaces (`sense_index.txt`). A lemma may contain\n\
         /// spaces. Noun senses come first, then verb, adjective and adverb senses,\n\
         /// each in WordNet's order.\n\
         #[cfg(feature = \"senses\")]\n\
         pub(crate) static SENSE_INDEX: &str = include_str!(\"sense_index.txt\");\n\n\
         /// Every synset with its member lemmas as WordNet writes them: one\n\
         /// `id<TAB>members` line per synset, sorted by id, the members separated by\n\
         /// `|` (`synsets.txt`).\n\
         #[cfg(feature = \"senses\")]\n\
         pub(crate) static SYNSETS: &str = include_str!(\"synsets.txt\");\n\n\
         /// Every synset with its gloss, the first definition WordNet gives it: one\n\
         /// `id<TAB>gloss` line per synset, sorted by id (`glosses.txt`).\n\
         #[cfg(feature = \"senses\")]\n\
         pub(crate) static GLOSSES: &str = include_str!(\"glosses.txt\");\n\n\
         /// The synsets directly related to each synset: one `id<TAB>links` line per\n\
         /// synset that has a link, sorted by id, the links separated by spaces\n\
         /// (`sense_relations.txt`). A link is a symbol (`&` similar, `@` hypernym,\n\
         /// `~` hyponym, `^` also see) and the target's id, similar links first, then\n\
         /// hypernym, hyponym and also-see, each in WordNet's order.\n\
         #[cfg(feature = \"senses\")]\n\
         pub(crate) static SENSE_RELATIONS: &str = include_str!(\"sense_relations.txt\");\n\n",
    );
    let _ = writeln!(
        d,
        "/// The edition of the pinned release the sense tables are generated from.\n\
         #[cfg(feature = \"senses\")]\n\
         pub(crate) const EDITION: &str = {:?};\n",
        manifest.edition
    );
    pair_table(
        &mut d,
        "FORM_TO_LEMMA",
        &[
            "Every WordNet noun form as `(form, lemma)`, sorted by `(form, lemma)` in",
            "byte order. A form may appear in several rows.",
        ],
        &[],
        &f2l,
    );
    d.push('\n');
    d.push_str(
        "/// The same pairs as an index into `FORM_TO_LEMMA`: row numbers ordered by\n\
         /// `(lemma, form)` in byte order, so a lemma's forms are adjacent. A lemma\n\
         /// may have several rows. It avoids storing every pair twice.\n\
         #[rustfmt::skip]\n\
         pub(crate) static LEMMA_TO_PLURAL: &[u16] = &[\n",
    );
    for line in l2p.chunks(16) {
        let nums: Vec<String> = line.iter().map(u16::to_string).collect();
        let _ = writeln!(d, "    {},", nums.join(", "));
    }
    d.push_str("];\n");
    for (name, what, pairs) in [
        ("VERB_FORMS", "verb", &verb_forms),
        ("ADJECTIVE_FORMS", "adjective", &adjective_forms),
        ("ADVERB_FORMS", "adverb", &adverb_forms),
    ] {
        d.push('\n');
        pair_table(
            &mut d,
            name,
            &[
                &format!(
                    "Every WordNet {what} form as `(form, lemma)` for a lemma in the matching"
                ),
                "word list or names list, sorted by `(form, lemma)` in byte order, without the policy's",
                "`LEMMA_EXCLUDED` rows. A form may appear in several rows.",
            ],
            &[],
            pairs,
        );
    }
    Ok(Outputs {
        nouns,
        names,
        others,
        verbs,
        adjectives,
        adverbs,
        verb_names,
        adjective_names,
        adverb_names,
        sense_index,
        synsets,
        glosses,
        sense_relations,
        data: d,
    })
}

fn write_atomic(path: &Path, contents: &str) -> Result<(), String> {
    let tmp = path.with_extension("tmp-gen");
    fs::write(&tmp, contents.as_bytes()).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("{}: {e}", path.display())
    })
}

pub fn write(root: &Path, out: &Outputs) -> Result<(), String> {
    for (rel, contents) in out.files() {
        write_atomic(&root.join(rel), contents)?;
        eprintln!("wrote {rel} ({} bytes)", contents.len());
    }
    Ok(())
}

/// Describe the first difference between two texts.
fn first_diff(old: &str, new: &str) -> String {
    let mut a = old.lines();
    let mut b = new.lines();
    let mut n = 1;
    loop {
        match (a.next(), b.next()) {
            (Some(x), Some(y)) if x == y => n += 1,
            (None, None) => return "line endings or trailing bytes differ".to_string(),
            (x, y) => {
                return format!(
                    "first difference at line {n}:\n    committed: {}\n    generated: {}",
                    x.unwrap_or("<end of file>"),
                    y.unwrap_or("<end of file>")
                )
            }
        }
    }
}

/// Compare with the committed files; no writes.
pub fn check(root: &Path, out: &Outputs) -> Result<(), String> {
    let mut diffs = Vec::new();
    for (rel, contents) in out.files() {
        match fs::read(root.join(rel)) {
            Ok(old) if old == contents.as_bytes() => {}
            Ok(old) => diffs.push(format!(
                "{rel} differs\n  {}",
                first_diff(&String::from_utf8_lossy(&old), contents)
            )),
            Err(e) => diffs.push(format!("{rel}: {e}")),
        }
    }
    if diffs.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{}\nrun `cargo xtask gen-data` to regenerate",
            diffs.join("\n")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wordnet::parse_reader;

    const FIXTURE: &str = include_str!("../tests/fixtures/mini.xml");

    fn manifest() -> Manifest {
        Manifest {
            name: "Mini".into(),
            edition: "0".into(),
            license: "CC-BY-4.0".into(),
            url: "https://example.invalid/mini.xml.gz".into(),
            sha256: "0".repeat(64),
        }
    }

    fn gen(xml: &str) -> Outputs {
        render(&manifest(), &parse_reader(xml.as_bytes()).unwrap(), &[]).unwrap()
    }

    /// The fixture with its lexical entries in reverse order.
    fn reversed(xml: &str) -> String {
        let start = xml.find("    <LexicalEntry").unwrap();
        let end = xml.rfind("</LexicalEntry>").unwrap() + "</LexicalEntry>".len();
        let mut entries: Vec<&str> = xml[start..end].split_inclusive("</LexicalEntry>").collect();
        entries.reverse();
        format!("{}{}{}", &xml[..start], entries.concat(), &xml[end..])
    }

    #[test]
    fn deterministic_and_order_independent() {
        let a = gen(FIXTURE);
        let b = gen(FIXTURE);
        let c = gen(&reversed(FIXTURE));
        assert_ne!(reversed(FIXTURE), FIXTURE);
        for ((_, x), ((_, y), (_, z))) in a.files().iter().zip(b.files().iter().zip(c.files())) {
            assert_eq!(x, y);
            assert_eq!(*x, z);
        }
    }

    #[test]
    fn extraction_rules() {
        let o = gen(FIXTURE);
        let nouns: Vec<&str> = o.nouns.lines().collect();
        assert_eq!(
            nouns,
            [
                "café",
                "fellow-traveler",
                "ferry",
                "gander",
                "lantern",
                "o'clock",
                "pip",
                "yakk"
            ]
        );
        assert!(o.nouns.ends_with('\n') && !o.nouns.contains("\n\n"));
        // multi-word dropped, verb and adjective ignored
        assert!(!o.nouns.contains("sorbet") && !o.data.contains("sorbet"));
        assert!(!o.nouns.contains("quillate") && !o.nouns.contains("brisk"));
        let forms = o.data.find("static VERB_FORMS").unwrap();
        let noun_forms = &o.data[..forms];
        assert!(
            !noun_forms.contains("ferried"),
            "verb forms stay out of the noun table"
        );
        // capitalised-only goes to names; "Pip" is shadowed by "pip"
        assert_eq!(o.names, "zorland\n");
        // a non-noun ending in `s` lands in others; "brisk" does not end in `s`
        assert_eq!(o.others, "perhaps\n");
        assert!(o.data.contains("static OTHERS"));
        // per part of speech: lower-case single-token lemmas, satellites as adjectives
        assert_eq!(o.verbs, "ferry\npip\nquillate\n");
        assert_eq!(o.adjectives, "brisk\ndrowsy\ngood\n");
        assert_eq!(o.adverbs, "perhaps\nwell\n");
        // capitalised-only lemmas per part of speech are their own lists
        assert_eq!(o.adjective_names, "gallic\n");
        assert_eq!((o.verb_names.as_str(), o.adverb_names.as_str()), ("", ""));
        assert!(o
            .data
            .contains("static ADJECTIVE_NAMES: &str = include_str!(\"adjective_names.txt\")"));
        assert!(o.data.contains(
            "static VERB_FORMS: &[(&str, &str)] = &[\n    (\"ferried\", \"ferry\"),\n];"
        ));
        assert!(o.data.contains(
            "static ADJECTIVE_FORMS: &[(&str, &str)] = &[\n    (\"better\", \"good\"),\n];"
        ));
        assert!(o.data.contains(
            "static ADVERB_FORMS: &[(&str, &str)] = &[\n    (\"better\", \"well\"),\n];"
        ));
        // forms, with apostrophes and non-ASCII escaped correctly
        assert!(o.data.contains("    (\"gandri\", \"gander\"),\n"));
        assert!(o.data.contains("    (\"o'clocks\", \"o'clock\"),\n"));
        assert!(o.data.contains("    (\"cafés\", \"café\"),\n"));
        assert!(o
            .data
            .contains("    (\"fellows-traveler\", \"fellow-traveler\"),\n"));
        // both directions are present and sorted
        let f2l = o.data.find("static FORM_TO_LEMMA").unwrap();
        let l2p = o.data.find("static LEMMA_TO_PLURAL").unwrap();
        assert!(f2l < l2p);
        assert!(o.data[l2p..].contains("&[u16]"));
        assert!(o.data[f2l..l2p].find("\"cafés\"") < o.data[f2l..l2p].find("\"yakken\""));
    }

    #[test]
    fn sense_tables() {
        let o = gen(FIXTURE);
        // One line per lower-cased lemma, multi-word ones included. "pip":
        // the noun written as the key, then "Pip", then the verb, whatever
        // their order in the file. "good": an adjective entry with a sense
        // in a satellite synset.
        assert_eq!(
            o.sense_index,
            "brisk\t00000015-s\n\
             café\t00000008-n\n\
             drowsy\t00000020-s\n\
             fellow-traveler\t00000007-n\n\
             ferry\t00000002-n 00000003-n 00000004-v\n\
             gallic\t00000021-a\n\
             gander\t00000006-n\n\
             good\t00000018-a 00000015-s\n\
             lantern\t00000001-n\n\
             o'clock\t00000012-n\n\
             perhaps\t00000016-r\n\
             pip\t00000011-n 00000010-n 00000017-v\n\
             quillate\t00000005-v\n\
             sorbet bar\t00000008-n\n\
             well\t00000022-r\n\
             yakk\t00000014-n\n\
             zorland\t00000009-n\n"
        );
        // Sorted by id, whatever the order in the file; members as written
        // and in the order of `members`.
        assert_eq!(
            o.synsets,
            "00000001-n\tlantern\n\
             00000002-n\tferry\n\
             00000003-n\tferry\n\
             00000004-v\tferry\n\
             00000005-v\tquillate\n\
             00000006-n\tgander\n\
             00000007-n\tfellow-traveler\n\
             00000008-n\tsorbet bar|café\n\
             00000009-n\tZorland\n\
             00000010-n\tPip\n\
             00000011-n\tpip\n\
             00000012-n\to'clock\n\
             00000014-n\tyakk\n\
             00000015-s\tgood|brisk\n\
             00000016-r\tperhaps\n\
             00000017-v\tpip\n\
             00000018-a\tgood\n\
             00000020-s\tdrowsy\n\
             00000021-a\tGallic\n\
             00000022-r\twell\n"
        );
        // The first definition only, unescaped; examples and relations are
        // not read.
        assert_eq!(
            o.glosses,
            "00000001-n\ta light in a case that can be carried\n\
             00000002-n\ta boat that carries people over a river\n\
             00000003-n\tthe place where such a boat lands\n\
             00000004-v\tcarry over water by boat\n\
             00000005-v\troll into small tubes\n\
             00000006-n\ta male goose\n\
             00000007-n\tone who travels the same road\n\
             00000008-n\ta small shop that serves ices & coffee\n\
             00000009-n\tan invented country\n\
             00000010-n\ta boy's name\n\
             00000011-n\ta small hard seed\n\
             00000012-n\tby the clock\n\
             00000014-n\ta long-haired ox\n\
             00000015-s\tquick and full of energy\n\
             00000016-r\tby chance\n\
             00000017-v\tdefeat by a narrow margin\n\
             00000018-a\thaving the qualities wanted\n\
             00000020-s\thalf asleep\n\
             00000021-a\tof or relating to Gaul\n\
             00000022-r\tin a good or proper manner\n"
        );
        // Kept relations only, sorted by id; the skipped type and the
        // relations of synsets without links leave no trace.
        assert_eq!(
            o.sense_relations,
            "00000001-n\t~00000002-n\n\
             00000002-n\t@00000001-n\n\
             00000004-v\t@00000005-v\n\
             00000005-v\t~00000004-v\n"
        );
    }

    #[test]
    fn sense_statics_need_the_feature() {
        let o = gen(FIXTURE);
        for (name, file) in [
            ("SENSE_INDEX", "sense_index.txt"),
            ("SYNSETS", "synsets.txt"),
            ("GLOSSES", "glosses.txt"),
            ("SENSE_RELATIONS", "sense_relations.txt"),
        ] {
            assert!(o.data.contains(&format!(
                "#[cfg(feature = \"senses\")]\npub(crate) static {name}: &str = include_str!(\"{file}\");\n"
            )));
        }
        // The edition is the manifest's.
        assert!(o
            .data
            .contains("#[cfg(feature = \"senses\")]\npub(crate) const EDITION: &str = \"0\";\n"));
        assert_eq!(o.data.matches("#[cfg(feature = \"senses\")]").count(), 5);
        // Nothing of the tables themselves is in data.rs.
        assert!(!o.data.contains("00000008-n") && !o.data.contains("Zorland"));
    }

    #[test]
    fn refuses_what_the_sense_tables_cannot_hold() {
        let xml = FIXTURE.replace(" members=\"e-well-r\"", " members=\"e-well-r e-nobody\"");
        assert_ne!(xml, FIXTURE);
        let wn = parse_reader(xml.as_bytes()).unwrap();
        let err = render(&manifest(), &wn, &[]).err().unwrap();
        assert!(err.starts_with("refusing to generate the sense tables: "));
        assert!(err.contains("oewn-00000022-r") && err.contains("e-nobody"));
    }

    #[test]
    fn lemma_excluded_rows_are_the_only_removal() {
        let wn = parse_reader(FIXTURE.as_bytes()).unwrap();
        let o = render(
            &manifest(),
            &wn,
            &[("better", PartOfSpeech::Adjective, "good")],
        )
        .unwrap();
        assert!(o
            .data
            .contains("static ADJECTIVE_FORMS: &[(&str, &str)] = &[\n];"));
        assert!(o.data.contains("(\"better\", \"well\")"));
        assert!(o.data.contains("(\"ferried\", \"ferry\")"));
        assert!(o.data.contains("ADJECTIVE_FORMS: 0"));
    }

    #[test]
    fn header_is_stable_and_timestamp_free() {
        let o = gen(FIXTURE);
        let header: String = o
            .data
            .lines()
            .take_while(|l| l.starts_with("//!"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(header.contains("@generated by `cargo xtask gen-data`"));
        assert!(
            header.contains("VERBS: 3")
                && header.contains("ADJECTIVES: 3")
                && header.contains("ADVERBS: 2")
                && header.contains("ADJECTIVE_NAMES: 1")
                && header.contains("VERB_NAMES: 0")
                && header.contains("VERB_FORMS: 1")
                && header.contains(&sha256_hex(o.verbs.as_bytes()))
                && header.contains("NOUNS: 8")
                && header.contains("NAMES: 1")
                && header.contains("OTHERS: 1")
                && header.contains("SENSE_INDEX: 17")
                && header.contains("SYNSETS: 20")
                && header.contains("GLOSSES: 20")
                && header.contains("SENSE_RELATIONS: 4")
        );
        assert!(header.contains(&sha256_hex(o.nouns.as_bytes())));
        for (file, text) in [
            ("sense_index.txt", &o.sense_index),
            ("synsets.txt", &o.synsets),
            ("glosses.txt", &o.glosses),
            ("sense_relations.txt", &o.sense_relations),
        ] {
            let line = format!("//! - {file} sha256: {}", sha256_hex(text.as_bytes()));
            assert!(header.contains(&line), "{line}");
        }
        for needle in ["/Users/", "/home/", "UTC", "2024", "2025", "2026"] {
            assert!(!header.contains(needle), "{needle}");
        }
    }

    #[test]
    fn check_reports_first_difference() {
        let o = gen(FIXTURE);
        let dir = std::env::temp_dir().join("moult-xtask-gen-check");
        fs::create_dir_all(dir.join("src")).unwrap();
        write(&dir, &o).unwrap();
        assert!(check(&dir, &o).is_ok());
        fs::write(dir.join(NAMES_PATH), "other\n").unwrap();
        let err = check(&dir, &o).unwrap_err();
        assert!(err.contains("src/names.txt") && err.contains("line 1"));
        // a stale sense table fails the check as well
        write(&dir, &o).unwrap();
        let stale = o.glosses.replacen("a male goose", "a goose", 1);
        fs::write(dir.join(GLOSSES_PATH), stale).unwrap();
        let err = check(&dir, &o).unwrap_err();
        assert!(err.contains("src/glosses.txt") && err.contains("line 6"));
        assert!(!err.contains("src/names.txt"));
        fs::remove_dir_all(&dir).unwrap();
    }
}
