//! Stream the WN-LMF XML and keep what the tables need from every entry, by
//! part of speech, and from every entry and synset for the sense tables.

use flate2::read::GzDecoder;
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::pos::PartOfSpeech;

#[derive(Default)]
pub struct Stats {
    pub noun_entries: usize,
    pub multi_word: usize,
    pub underscore: usize,
    pub noun_forms_total: usize,
}

/// What the lemma tables keep for one non-noun part of speech.
#[derive(Default)]
pub struct PosTables {
    /// Entries of this part of speech, before any filtering.
    pub entries: usize,
    /// Entries with a space in the lemma (dropped).
    pub multi_word: usize,
    /// `<Form>` elements of all entries of this part of speech.
    pub forms_total: usize,
    /// Single-token lemmas written entirely in lower case.
    pub lemmas: BTreeSet<String>,
    /// Lower-cased single-token lemmas written with some upper case and not
    /// also written entirely in lower case in this part of speech. Known
    /// words, like NAMES for nouns: never the target of a suffix rule.
    pub capitalised: BTreeSet<String>,
    /// `(form, lemma)`, both lower-cased and single-token, from entries whose
    /// lemma is in `lemmas` or `capitalised`.
    pub forms: BTreeSet<(String, String)>,
    /// Forms and senses of capitalised entries, held until every entry has
    /// been seen and it is known which of them are capitalised-only.
    pending: Vec<(String, u32, Vec<String>)>,
    /// Lower-cased lemma to its sense count in this part of speech.
    pub senses: BTreeMap<String, u32>,
}

impl PosTables {
    /// Whether `w` is a lemma, or a capitalised-only one.
    pub fn is_known(&self, w: &str) -> bool {
        self.lemmas.contains(w) || self.capitalised.contains(w)
    }

    /// Keep the forms and senses of the capitalised-only entries.
    fn finish(&mut self) {
        for (lc, senses, forms) in std::mem::take(&mut self.pending) {
            if self.lemmas.contains(&lc) {
                continue;
            }
            self.capitalised.insert(lc.clone());
            *self.senses.entry(lc.clone()).or_insert(0) += senses;
            for f in forms {
                let f = f.to_lowercase();
                if !f.contains(char::is_whitespace) {
                    self.forms.insert((f, lc.clone()));
                }
            }
        }
    }

    pub fn senses_of(&self, w: &str) -> u32 {
        self.senses.get(w).copied().unwrap_or(0)
    }
}

/// One `<LexicalEntry>` as the sense tables read it, nothing dropped or
/// lower-cased.
#[derive(Default)]
pub struct SenseEntry {
    pub id: String,
    /// The lemma's `writtenForm`.
    pub written: String,
    /// The lemma's `partOfSpeech` code ("n", "v", "a", "s" or "r").
    pub pos: String,
    /// The `synset` of every `<Sense>`, in element order.
    pub synsets: Vec<String>,
}

/// One `<Synset>` as the sense tables read it.
#[derive(Default)]
pub struct Synset {
    pub id: String,
    /// The `partOfSpeech` code.
    pub pos: String,
    /// The lexical entry ids of `members`, in attribute order.
    pub members: Vec<String>,
    /// The unescaped text of the first `<Definition>`.
    pub definition: Option<String>,
    /// How many `<Definition>` elements the synset has.
    pub definitions: usize,
    /// `(relType, target)` of every `<SynsetRelation>`, in element order, as
    /// written (a missing attribute is the empty string).
    pub relations: Vec<(String, String)>,
}

#[derive(Default)]
pub struct Wordnet {
    /// Single-token lemmas written entirely in lower case.
    pub nouns: BTreeSet<String>,
    /// Single-token lemmas written with some upper case whose lower-cased
    /// spelling is not in `nouns`.
    pub names: BTreeSet<String>,
    /// Lower-cased single-token lemmas ending in `s` of entries of any other
    /// part of speech, minus every word in `nouns` or `names`.
    pub others: BTreeSet<String>,
    /// `(form, lemma)`, both lower-cased, from single-token noun entries.
    pub forms: BTreeSet<(String, String)>,
    /// Lower-cased lemma to its total sense count.
    pub senses: BTreeMap<String, u32>,
    pub verb: PosTables,
    /// Adjectives, adjective satellites included.
    pub adjective: PosTables,
    pub adverb: PosTables,
    pub stats: Stats,
    /// Every lexical entry, in document order, for the sense tables.
    pub sense_entries: Vec<SenseEntry>,
    /// Every synset, in document order.
    pub synsets: Vec<Synset>,
}

/// The parts of speech with their own lemma tables.
pub const LEMMA_POS: [PartOfSpeech; 3] = [
    PartOfSpeech::Verb,
    PartOfSpeech::Adjective,
    PartOfSpeech::Adverb,
];

impl Wordnet {
    /// The lemma tables of a part of speech other than noun.
    ///
    /// # Panics
    ///
    /// On `PartOfSpeech::Noun`, whose tables are the fields of `Wordnet`.
    pub fn of(&self, pos: PartOfSpeech) -> &PosTables {
        match pos {
            PartOfSpeech::Verb => &self.verb,
            PartOfSpeech::Adjective => &self.adjective,
            PartOfSpeech::Adverb => &self.adverb,
            _ => panic!("nouns have no PosTables"),
        }
    }

    pub fn is_noun(&self, w: &str) -> bool {
        self.nouns.contains(w)
    }

    pub fn is_known(&self, w: &str) -> bool {
        self.nouns.contains(w) || self.names.contains(w)
    }

    pub fn senses_of(&self, w: &str) -> u32 {
        self.senses.get(w).copied().unwrap_or(0)
    }
}

struct Entry {
    pos: PartOfSpeech,
    lemma: String,
    senses: u32,
    forms: Vec<String>,
}

fn attr(e: &BytesStart, key: &str) -> Result<Option<String>, String> {
    for a in e.attributes() {
        let a = a.map_err(|e| format!("xml attribute: {e}"))?;
        if a.key.as_ref() == key {
            let v = a
                .normalized_value(quick_xml::XmlVersion::Explicit1_0)
                .map_err(|e| format!("xml attribute: {e}"))?;
            return Ok(Some(v.into_owned()));
        }
    }
    Ok(None)
}

pub fn parse(path: &Path) -> Result<Wordnet, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse_reader(BufReader::new(GzDecoder::new(file)))
}

/// Parse WN-LMF XML from any buffered reader (the release is gzipped; tests
/// pass plain XML).
pub fn parse_reader<R: BufRead>(input: R) -> Result<Wordnet, String> {
    let mut reader = Reader::from_reader(input);
    let mut buf = Vec::new();
    let mut entries: Vec<Entry> = Vec::new();
    let mut current: Option<Entry> = None;
    let mut others: Vec<String> = Vec::new();
    // Between a `LexicalEntry` start and its `Lemma`.
    let mut pending = false;
    let mut sense_entries: Vec<SenseEntry> = Vec::new();
    let mut sense_entry: Option<SenseEntry> = None;
    let mut synsets: Vec<Synset> = Vec::new();
    let mut synset: Option<Synset> = None;
    // The text of a synset's first `Definition`, while inside it.
    let mut definition: Option<String> = None;
    loop {
        let ev = reader
            .read_event_into(&mut buf)
            .map_err(|e| format!("xml at byte {}: {e}", reader.buffer_position()))?;
        match &ev {
            Event::Eof => break,
            Event::Start(e) | Event::Empty(e) => match e.name().as_ref() {
                "LexicalEntry" => {
                    current = None;
                    pending = true;
                    sense_entry = Some(SenseEntry {
                        id: attr(e, "id")?.unwrap_or_default(),
                        ..SenseEntry::default()
                    });
                }
                "Lemma" => {
                    if let (true, Some(code)) = (pending, attr(e, "partOfSpeech")?) {
                        let pos = match code.as_str() {
                            "n" => Some(PartOfSpeech::Noun),
                            "v" => Some(PartOfSpeech::Verb),
                            "a" | "s" => Some(PartOfSpeech::Adjective),
                            "r" => Some(PartOfSpeech::Adverb),
                            _ => None,
                        };
                        let written = attr(e, "writtenForm")?.unwrap_or_default();
                        if code != "n" && !written.is_empty() {
                            others.push(written.clone());
                        }
                        if let Some(se) = sense_entry.as_mut() {
                            se.written = written.clone();
                            se.pos = code;
                        }
                        current = pos.map(|pos| Entry {
                            pos,
                            lemma: written,
                            senses: 0,
                            forms: Vec::new(),
                        });
                    }
                }
                "Form" => {
                    if let Some(cur) = current.as_mut() {
                        if let Some(f) = attr(e, "writtenForm")? {
                            cur.forms.push(f);
                        }
                    }
                }
                "Sense" => {
                    if let Some(cur) = current.as_mut() {
                        cur.senses += 1;
                    }
                    if let Some(se) = sense_entry.as_mut() {
                        se.synsets.push(attr(e, "synset")?.unwrap_or_default());
                    }
                }
                "Synset" => {
                    let s = Synset {
                        id: attr(e, "id")?.unwrap_or_default(),
                        pos: attr(e, "partOfSpeech")?.unwrap_or_default(),
                        members: attr(e, "members")?
                            .unwrap_or_default()
                            .split_whitespace()
                            .map(str::to_owned)
                            .collect(),
                        ..Synset::default()
                    };
                    if matches!(ev, Event::Empty(_)) {
                        synsets.push(s);
                    } else {
                        synset = Some(s);
                    }
                }
                "SynsetRelation" => {
                    // A relation that belongs to no synset would escape the
                    // checks of the relations table.
                    let s = synset.as_mut().ok_or_else(|| {
                        format!(
                            "xml at byte {}: a SynsetRelation outside a Synset",
                            reader.buffer_position()
                        )
                    })?;
                    s.relations.push((
                        attr(e, "relType")?.unwrap_or_default(),
                        attr(e, "target")?.unwrap_or_default(),
                    ));
                }
                "Definition" => {
                    if let Some(s) = synset.as_mut() {
                        s.definitions += 1;
                        if s.definitions == 1 {
                            if matches!(ev, Event::Empty(_)) {
                                s.definition = Some(String::new());
                            } else {
                                definition = Some(String::new());
                            }
                        }
                    }
                }
                _ => {}
            },
            Event::Text(t) => {
                if let Some(d) = definition.as_mut() {
                    d.push_str(&t.xml10_content());
                }
            }
            Event::CData(t) => {
                if let Some(d) = definition.as_mut() {
                    d.push_str(t);
                }
            }
            Event::GeneralRef(r) => {
                if let Some(d) = definition.as_mut() {
                    let at = reader.buffer_position();
                    match r
                        .resolve_char_ref()
                        .map_err(|e| format!("xml at byte {at}: {e}"))?
                    {
                        Some(c) => d.push(c),
                        None => d.push_str(resolve_predefined_entity(r).ok_or_else(|| {
                            format!("xml at byte {at}: unknown entity &{};", &**r)
                        })?),
                    }
                }
            }
            Event::End(e) => match e.name().as_ref() {
                "LexicalEntry" => {
                    if let Some(cur) = current.take() {
                        entries.push(cur);
                    }
                    pending = false;
                    sense_entries.extend(sense_entry.take());
                }
                "Definition" => {
                    if let (Some(s), Some(d)) = (synset.as_mut(), definition.take()) {
                        s.definition = Some(d);
                    }
                }
                "Synset" => synsets.extend(synset.take()),
                _ => {}
            },
            _ => {}
        }
        buf.clear();
    }
    let mut wn = build(entries, others);
    wn.sense_entries = sense_entries;
    wn.synsets = synsets;
    Ok(wn)
}

fn build(entries: Vec<Entry>, other_lemmas: Vec<String>) -> Wordnet {
    let mut wn = Wordnet::default();
    let mut capitalised = BTreeSet::new();
    for e in entries {
        if e.pos != PartOfSpeech::Noun {
            wn.add_lemma_entry(e);
            continue;
        }
        wn.stats.noun_entries += 1;
        wn.stats.noun_forms_total += e.forms.len();
        if e.lemma.contains('_') {
            wn.stats.underscore += 1;
        }
        if e.lemma.contains(' ') {
            wn.stats.multi_word += 1;
            continue;
        }
        let lc = e.lemma.to_lowercase();
        if lc == e.lemma {
            wn.nouns.insert(lc.clone());
        } else {
            capitalised.insert(lc.clone());
        }
        *wn.senses.entry(lc.clone()).or_insert(0) += e.senses;
        for f in e.forms {
            wn.forms.insert((f.to_lowercase(), lc.clone()));
        }
    }
    for tables in [&mut wn.verb, &mut wn.adjective, &mut wn.adverb] {
        tables.finish();
    }
    wn.names = capitalised.difference(&wn.nouns).cloned().collect();
    wn.others = other_lemmas
        .iter()
        .filter(|w| !w.contains(char::is_whitespace) && !w.contains('_'))
        .map(|w| w.to_lowercase())
        .filter(|w| w.ends_with('s') && !wn.nouns.contains(w) && !wn.names.contains(w))
        .collect();
    wn
}

impl Wordnet {
    /// Add a verb, adjective or adverb entry: single-token lemmas, with their
    /// lower-cased single-token forms and senses. Those written with upper case
    /// wait in `pending` until `finish`.
    fn add_lemma_entry(&mut self, e: Entry) {
        let tables = match e.pos {
            PartOfSpeech::Verb => &mut self.verb,
            PartOfSpeech::Adjective => &mut self.adjective,
            PartOfSpeech::Adverb => &mut self.adverb,
            _ => return,
        };
        tables.entries += 1;
        tables.forms_total += e.forms.len();
        if e.lemma.contains(' ') {
            tables.multi_word += 1;
            return;
        }
        let lc = e.lemma.to_lowercase();
        if lc != e.lemma {
            tables.pending.push((lc, e.senses, e.forms));
            return;
        }
        tables.lemmas.insert(e.lemma.clone());
        *tables.senses.entry(e.lemma.clone()).or_insert(0) += e.senses;
        for f in e.forms {
            let f = f.to_lowercase();
            if !f.contains(char::is_whitespace) {
                tables.forms.insert((f, e.lemma.clone()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_nouns_names_and_multiword() {
        let entry = |lemma: &str, senses, forms: &[&str]| Entry {
            pos: PartOfSpeech::Noun,
            lemma: lemma.into(),
            senses,
            forms: forms.iter().map(|s| s.to_string()).collect(),
        };
        let wn = build(
            vec![
                entry("mouse", 2, &["mice"]),
                entry("Mouse", 1, &[]),
                entry("Kansas", 1, &[]),
                entry("ice cream", 1, &[]),
            ],
            vec![
                "Perhaps".into(),
                "mouse".into(),
                "go on".into(),
                "kansas".into(),
                "run".into(),
            ],
        );
        assert!(wn.is_noun("mouse") && !wn.is_noun("kansas"));
        assert!(wn.names.contains("kansas") && !wn.names.contains("mouse"));
        assert_eq!(wn.stats.multi_word, 1);
        // other parts of speech: only `-s` words that are neither noun nor name
        assert_eq!(wn.others.iter().collect::<Vec<_>>(), ["perhaps"]);
        assert_eq!(wn.senses_of("mouse"), 3);
        assert!(wn.forms.contains(&("mice".into(), "mouse".into())));
    }

    #[test]
    fn reads_entries_and_synsets_for_the_sense_tables() {
        let xml = r#"<LexicalResource><Lexicon>
            <LexicalEntry id="e-b">
              <Lemma writtenForm="Staff Member" partOfSpeech="n"><Pronunciation>x</Pronunciation></Lemma>
              <Form writtenForm="Staff Members"/>
              <Sense id="s1" synset="w-2"><SenseRelation relType="similar" target="s2"/></Sense>
              <Sense id="s2" synset="w-1"/>
            </LexicalEntry>
            <LexicalEntry id="e-a"><Lemma writtenForm="odd" partOfSpeech="x"/><Sense id="s3" synset="w-2"/></LexicalEntry>
            <LexicalEntry id="e-c"><Lemma writtenForm="bare" partOfSpeech="s"/></LexicalEntry>
            <Synset id="w-2" ili="i1" members="e-b  e-a" partOfSpeech="n" lexfile="noun.person">
              <Definition>the cat&apos;s <![CDATA[<own>]]> &amp; &#233;&#x74;&#xE9;</Definition>
              <Definition>second</Definition>
              <ILIDefinition>not read</ILIDefinition>
              <Example>not read either</Example>
              <SynsetRelation relType="hypernym" target="w-1"/>
              <SynsetRelation relType="similar" target="w-0"/>
              <SynsetRelation relType="hyponym"/>
            </Synset>
            <Synset id="w-1" partOfSpeech="v"><Definition/><Definition>late</Definition></Synset>
            <Synset id="w-0" members="e-c" partOfSpeech="s"/>
            <Synset id="w-3" members="e-c" partOfSpeech="s"><Example>no definition</Example></Synset>
        </Lexicon></LexicalResource>"#;
        let wn = parse_reader(xml.as_bytes()).unwrap();
        // every entry, in document order, as written; unknown codes included
        let entries: Vec<(&str, &str, &str, Vec<&str>)> = wn
            .sense_entries
            .iter()
            .map(|e| {
                let synsets = e.synsets.iter().map(String::as_str).collect();
                (e.id.as_str(), e.written.as_str(), e.pos.as_str(), synsets)
            })
            .collect();
        assert_eq!(
            entries,
            [
                ("e-b", "Staff Member", "n", vec!["w-2", "w-1"]),
                ("e-a", "odd", "x", vec!["w-2"]),
                ("e-c", "bare", "s", vec![]),
            ]
        );
        type Row<'a> = (&'a str, &'a str, Vec<&'a str>, Option<&'a str>, usize);
        let synsets: Vec<Row> = wn
            .synsets
            .iter()
            .map(|s| {
                let members = s.members.iter().map(String::as_str).collect();
                let definition = s.definition.as_deref();
                (
                    s.id.as_str(),
                    s.pos.as_str(),
                    members,
                    definition,
                    s.definitions,
                )
            })
            .collect();
        assert_eq!(
            synsets,
            [
                (
                    "w-2",
                    "n",
                    vec!["e-b", "e-a"],
                    Some("the cat's <own> & été"),
                    2
                ),
                ("w-1", "v", vec![], Some(""), 2),
                ("w-0", "s", vec!["e-c"], None, 0),
                ("w-3", "s", vec!["e-c"], None, 0),
            ]
        );
        // synset relations as written, in element order; sense relations
        // are not read
        let relations: Vec<Vec<(&str, &str)>> = wn
            .synsets
            .iter()
            .map(|s| {
                s.relations
                    .iter()
                    .map(|(t, g)| (t.as_str(), g.as_str()))
                    .collect()
            })
            .collect();
        assert_eq!(
            relations,
            [
                vec![("hypernym", "w-1"), ("similar", "w-0"), ("hyponym", "")],
                vec![],
                vec![],
                vec![],
            ]
        );
        // the word tables see what they saw before
        assert_eq!(wn.stats.noun_entries, 1);
        assert_eq!(wn.stats.multi_word, 1);
        assert_eq!(wn.adjective.lemmas.iter().collect::<Vec<_>>(), ["bare"]);

        let err = parse_reader(
            "<Synset id=\"w-1\"><Definition>a &nbsp; b</Definition></Synset>".as_bytes(),
        )
        .err()
        .unwrap();
        assert!(err.contains("unknown entity &nbsp;"), "{err}");

        // A relation after a closed synset, or after an empty one, belongs
        // to none.
        for xml in [
            "<Synset id=\"w-1\"></Synset><SynsetRelation relType=\"similar\" target=\"w-1\"/>",
            "<Synset id=\"w-1\"/><SynsetRelation relType=\"instance_hypernym\" target=\"w-1\"/>",
        ] {
            let err = parse_reader(xml.as_bytes()).err().unwrap();
            assert!(err.contains("SynsetRelation outside a Synset"), "{err}");
        }
    }

    #[test]
    fn keeps_verbs_adjectives_and_adverbs_apart() {
        let entry = |pos, lemma: &str, senses, forms: &[&str]| Entry {
            pos,
            lemma: lemma.into(),
            senses,
            forms: forms.iter().map(|s| s.to_string()).collect(),
        };
        use PartOfSpeech::*;
        let wn = build(
            vec![
                entry(Noun, "ferry", 1, &[]),
                entry(Verb, "ferry", 2, &["Ferried"]),
                entry(Verb, "ferry", 1, &[]),
                entry(Verb, "Iowa", 1, &["Iowas"]),
                entry(Verb, "Ferry", 1, &["Ferries"]),
                entry(Verb, "go on", 1, &["goes on"]),
                entry(Adjective, "good", 5, &["better"]),
                entry(Adverb, "well", 3, &["better", "best of all"]),
            ],
            vec![],
        );
        assert_eq!(wn.verb.lemmas.iter().collect::<Vec<_>>(), ["ferry"]);
        // "Iowa" is capitalised-only: known, with its forms, but not a lemma
        assert_eq!(wn.verb.capitalised.iter().collect::<Vec<_>>(), ["iowa"]);
        assert!(wn.verb.is_known("iowa") && !wn.verb.lemmas.contains("iowa"));
        assert!(wn.verb.forms.contains(&("iowas".into(), "iowa".into())));
        assert_eq!(wn.verb.senses_of("ferry"), 3);
        assert_eq!(wn.verb.entries, 5);
        // "Ferry" is shadowed by "ferry": neither capitalised-only nor its forms
        assert!(!wn.verb.forms.contains(&("ferries".into(), "ferry".into())));
        assert_eq!(wn.verb.multi_word, 1);
        assert!(wn.verb.forms.contains(&("ferried".into(), "ferry".into())));
        assert_eq!(wn.verb.forms.len(), 2);
        assert!(wn
            .adjective
            .forms
            .contains(&("better".into(), "good".into())));
        assert!(wn.adverb.forms.contains(&("better".into(), "well".into())));
        assert_eq!(wn.adverb.forms.len(), 1);
        // the noun tables see only the noun entry
        assert!(wn.forms.is_empty() && wn.is_noun("ferry"));
        assert_eq!(wn.senses_of("ferry"), 1);
        assert_eq!(wn.of(Adverb).senses_of("well"), 3);
    }
}
