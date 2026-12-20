//! The sense tables: lemma to synset ids, synset id to member lemmas, synset
//! id to gloss, synset id to related synsets. `build` is a pure function of
//! the parsed entries and synsets, and refuses anything the table format
//! cannot hold.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::wordnet::{SenseEntry, Synset, Wordnet};

/// The prefix of every synset id in the release; the tables drop it.
const ID_PREFIX: &str = "oewn-";

/// The four table texts. Each is one `key<TAB>value` line per key,
/// `\n`-terminated, sorted by the key's bytes.
pub struct SenseTables {
    /// Lower-cased lemma to the synset ids of its senses, space-separated.
    pub index: String,
    /// Synset id to its member lemmas as written, `|`-separated.
    pub synsets: String,
    /// Synset id to its first definition.
    pub glosses: String,
    /// Synset id to its links, space-separated: a symbol byte (`&` similar,
    /// `@` hypernym, `~` hyponym, `^` also see) and the target's id. Only
    /// synsets with a link have a line.
    pub relations: String,
    pub stats: Stats,
}

/// The relation types the table keeps, in link order, with WordNet's pointer
/// symbols.
pub const KINDS: [(&str, char); 4] = [
    ("similar", '&'),
    ("hypernym", '@'),
    ("hyponym", '~'),
    ("also", '^'),
];

/// The rank in `KINDS` of the type that mirrors the given one.
fn mirror(rank: usize) -> usize {
    match rank {
        1 => 2,
        2 => 1,
        r => r,
    }
}

/// The relation types of the 2026 release that the table leaves out. Any
/// other type stops the generator, so that a person decides about it. This
/// deliberately leaves out `instance_hypernym` and `instance_hyponym`: the 2026
/// release has none, and if a later one does they must not be dropped silently.
const SKIPPED: [&str; 17] = [
    "domain_topic",
    "has_domain_topic",
    "mero_part",
    "holo_part",
    "exemplifies",
    "is_exemplified_by",
    "attribute",
    "mero_substance",
    "holo_substance",
    "holo_member",
    "mero_member",
    "entails",
    "is_entailed_by",
    "is_caused_by",
    "causes",
    "has_domain_region",
    "domain_region",
];

#[derive(Default)]
pub struct Stats {
    /// Lexical entries with at least one sense.
    pub entries: usize,
    pub keys: usize,
    pub synsets: usize,
    /// Keys containing a space.
    pub multiword_keys: usize,
    /// Keys whose entries are written in more than one way ("china", "China").
    pub multi_form_keys: usize,
    /// Synsets with more than one `<Definition>`; only the first is kept.
    pub multi_definition: usize,
    /// The longest index line in bytes, without its newline, and its key.
    pub longest_line: (usize, String),
    /// Lines of the relations table.
    pub relation_lines: usize,
    /// Links in all, and per kind in `KINDS` order.
    pub links: usize,
    pub links_by_kind: [usize; 4],
    /// The most links on one synset, and its id.
    pub most_links: (usize, String),
}

/// The rank of an entry's part of speech on an index line: noun, verb,
/// adjective (satellites included), adverb.
fn pos_rank(code: &str) -> Option<u8> {
    match code {
        "n" => Some(0),
        "v" => Some(1),
        "a" | "s" => Some(2),
        "r" => Some(3),
        _ => None,
    }
}

/// A synset id without its prefix (`NNNNNNNN-p`), if it has the release's
/// shape and its letter is the synset's part of speech.
fn short_id(s: &Synset) -> Result<&str, String> {
    let short = s.id.strip_prefix(ID_PREFIX).unwrap_or("");
    let b = short.as_bytes();
    let shaped = b.len() == 10
        && b[..8].iter().all(u8::is_ascii_digit)
        && b[8] == b'-'
        && matches!(b[9], b'n' | b'v' | b'a' | b's' | b'r');
    if !shaped {
        return Err(format!(
            "synset id {:?} does not match oewn-[0-9]{{8}}-[nvasr]",
            s.id
        ));
    }
    if short[9..] != s.pos {
        return Err(format!(
            "synset {}: the id's letter differs from partOfSpeech {:?}",
            s.id, s.pos
        ));
    }
    Ok(short)
}

/// A lemma can be a key and a member only if no separator of the tables
/// occurs in it.
fn check_written(e: &SenseEntry) -> Result<(), String> {
    let w = e.written.as_str();
    let problem = if w.is_empty() {
        "is empty"
    } else if w.trim() != w {
        "has leading or trailing whitespace"
    } else if w.contains(['\t', '\n', '\r', '|']) {
        "contains a tab, a newline or `|`"
    } else {
        return Ok(());
    };
    Err(format!("entry {}: written form {w:?} {problem}", e.id))
}

/// Build the four tables, or say which entry or synset they cannot hold.
pub fn build(wn: &Wordnet) -> Result<SenseTables, String> {
    let entries = &wn.sense_entries;
    let mut stats = Stats::default();

    let mut entry_at: HashMap<&str, usize> = HashMap::new();
    for (i, e) in entries.iter().enumerate() {
        if entry_at.insert(&e.id, i).is_some() {
            return Err(format!("entry id {:?} occurs twice", e.id));
        }
    }
    let mut short_ids = Vec::with_capacity(wn.synsets.len());
    let mut synset_at: HashMap<&str, usize> = HashMap::new();
    for (i, s) in wn.synsets.iter().enumerate() {
        short_ids.push(short_id(s)?);
        if synset_at.insert(&s.id, i).is_some() {
            return Err(format!("synset id {} occurs twice", s.id));
        }
    }

    // Per key, its entries with their rank; per synset, the entries with a
    // sense pointing at it.
    let mut keys: BTreeMap<String, Vec<(u8, &SenseEntry)>> = BTreeMap::new();
    let mut pointing: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); wn.synsets.len()];
    for (i, e) in entries.iter().enumerate() {
        if e.synsets.is_empty() {
            continue;
        }
        stats.entries += 1;
        check_written(e)?;
        let rank = pos_rank(&e.pos)
            .ok_or_else(|| format!("entry {}: unknown part of speech {:?}", e.id, e.pos))?;
        for id in &e.synsets {
            let at = *synset_at.get(id.as_str()).ok_or_else(|| {
                format!(
                    "entry {}: a sense points at synset {id:?}, which does not exist",
                    e.id
                )
            })?;
            // The index ranks an id by its entry and the lookup reads the part
            // of speech from the id, so the two must agree.
            let synset = &wn.synsets[at];
            if pos_rank(&synset.pos) != Some(rank) {
                return Err(format!(
                    "entry {}: its part of speech is {:?}, but its sense points at synset {id}, which is {:?}",
                    e.id, e.pos, synset.pos
                ));
            }
            pointing[at].insert(i);
        }
        keys.entry(e.written.to_lowercase())
            .or_default()
            .push((rank, e));
    }

    let mut index = String::new();
    for (key, group) in &mut keys {
        // Stable: entries that tie keep document order.
        group.sort_by(|(ra, a), (rb, b)| {
            (ra, a.written != *key, &a.written).cmp(&(rb, b.written != *key, &b.written))
        });
        let mut ids: Vec<&str> = Vec::new();
        for id in group.iter().flat_map(|(_, e)| &e.synsets) {
            let short = short_ids[synset_at[id.as_str()]];
            if !ids.contains(&short) {
                ids.push(short);
            }
        }
        let line = format!("{key}\t{}", ids.join(" "));
        if line.len() > stats.longest_line.0 {
            stats.longest_line = (line.len(), key.clone());
        }
        stats.multiword_keys += usize::from(key.contains(' '));
        let first = group.first().map(|(_, e)| &e.written);
        stats.multi_form_keys += usize::from(group.iter().any(|(_, e)| Some(&e.written) != first));
        index.push_str(&line);
        index.push('\n');
    }
    stats.keys = keys.len();

    let mut rows: Vec<(&str, String, &str)> = Vec::with_capacity(wn.synsets.len());
    for (at, s) in wn.synsets.iter().enumerate() {
        if s.members.is_empty() {
            return Err(format!("synset {} has no members", s.id));
        }
        let mut member_set = BTreeSet::new();
        let mut written: Vec<&str> = Vec::new();
        for m in &s.members {
            let i = *entry_at
                .get(m.as_str())
                .ok_or_else(|| format!("synset {}: member {m:?} has no entry", s.id))?;
            member_set.insert(i);
            let w = entries[i].written.as_str();
            if !written.contains(&w) {
                written.push(w);
            }
        }
        if let Some(&i) = member_set.symmetric_difference(&pointing[at]).next() {
            let id = &entries[i].id;
            return Err(if member_set.contains(&i) {
                format!("synset {}: member {id} has no sense pointing at it", s.id)
            } else {
                format!(
                    "synset {}: entry {id} has a sense pointing at it but is not a member",
                    s.id
                )
            });
        }
        let gloss = s
            .definition
            .as_deref()
            .ok_or_else(|| format!("synset {} has no definition", s.id))?;
        if gloss.trim().is_empty() {
            return Err(format!("synset {}: the first definition is empty", s.id));
        }
        if gloss.contains(['\t', '\n', '\r']) {
            return Err(format!(
                "synset {}: the gloss {gloss:?} contains a tab or a newline",
                s.id
            ));
        }
        stats.multi_definition += usize::from(s.definitions > 1);
        rows.push((short_ids[at], written.join("|"), gloss));
    }
    rows.sort_unstable_by_key(|r| r.0);
    stats.synsets = rows.len();

    let mut links: Vec<(usize, usize, usize)> = Vec::new();
    let mut seen: BTreeSet<(usize, usize, usize)> = BTreeSet::new();
    for (at, s) in wn.synsets.iter().enumerate() {
        for (kind, target) in &s.relations {
            let Some(rank) = KINDS.iter().position(|(k, _)| k == kind) else {
                if SKIPPED.contains(&kind.as_str()) {
                    continue;
                }
                return Err(format!(
                    "synset {}: relation type {kind:?} is neither kept nor known to be skipped",
                    s.id
                ));
            };
            let to = *synset_at.get(target.as_str()).ok_or_else(|| {
                format!("synset {}: {kind} target {target:?} is not a synset", s.id)
            })?;
            if to == at {
                return Err(format!(
                    "synset {}: {kind} target is the synset itself",
                    s.id
                ));
            }
            if !seen.insert((at, rank, to)) {
                return Err(format!("synset {}: {kind} {target} occurs twice", s.id));
            }
            links.push((at, rank, to));
        }
    }
    for &(at, rank, to) in &links {
        if !seen.contains(&(to, mirror(rank), at)) {
            return Err(format!(
                "synset {}: {} {} has no {} back",
                wn.synsets[at].id,
                KINDS[rank].0,
                wn.synsets[to].id,
                KINDS[mirror(rank)].0
            ));
        }
    }
    // Stable: a kind keeps the release's order.
    links.sort_by_key(|&(at, rank, _)| (short_ids[at], rank));
    let mut relations = String::new();
    let mut i = 0;
    while i < links.len() {
        let at = links[i].0;
        let n = links[i..].iter().take_while(|l| l.0 == at).count();
        let line: Vec<String> = links[i..i + n]
            .iter()
            .map(|&(_, rank, to)| format!("{}{}", KINDS[rank].1, short_ids[to]))
            .collect();
        for &(_, rank, _) in &links[i..i + n] {
            stats.links_by_kind[rank] += 1;
        }
        if n > stats.most_links.0 {
            stats.most_links = (n, short_ids[at].to_owned());
        }
        relations.push_str(&format!("{}\t{}\n", short_ids[at], line.join(" ")));
        stats.relation_lines += 1;
        i += n;
    }
    stats.links = links.len();

    let mut synsets = String::new();
    let mut glosses = String::new();
    for (id, members, gloss) in &rows {
        synsets.push_str(&format!("{id}\t{members}\n"));
        glosses.push_str(&format!("{id}\t{gloss}\n"));
    }
    Ok(SenseTables {
        index,
        synsets,
        glosses,
        relations,
        stats,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wordnet::parse_reader;

    /// A lexicon with the given entries and synsets.
    fn tables(entries: &str, synsets: &str) -> Result<SenseTables, String> {
        let xml =
            format!("<LexicalResource><Lexicon>{entries}{synsets}</Lexicon></LexicalResource>");
        build(&parse_reader(xml.as_bytes()).unwrap())
    }

    fn entry(id: &str, written: &str, pos: &str, synsets: &[&str]) -> String {
        let senses: String = synsets
            .iter()
            .map(|s| format!("<Sense id=\"x\" synset=\"oewn-{s}\"/>"))
            .collect();
        format!(
            "<LexicalEntry id=\"{id}\"><Lemma writtenForm=\"{written}\" partOfSpeech=\"{pos}\"/>{senses}</LexicalEntry>"
        )
    }

    fn synset(id: &str, members: &str, definitions: &[&str]) -> String {
        let pos = &id[id.len() - 1..];
        let defs: String = definitions
            .iter()
            .map(|d| format!("<Definition>{d}</Definition>"))
            .collect();
        format!(
            "<Synset id=\"oewn-{id}\" members=\"{members}\" partOfSpeech=\"{pos}\">{defs}</Synset>"
        )
    }

    /// A synset with `(relType, target id)` relations, in the given order.
    fn linked(id: &str, relations: &[(&str, &str)]) -> String {
        let pos = &id[id.len() - 1..];
        let rels: String = relations
            .iter()
            .map(|(t, g)| format!("<SynsetRelation relType=\"{t}\" target=\"oewn-{g}\"/>"))
            .collect();
        format!(
            "<Synset id=\"oewn-{id}\" members=\"a\" partOfSpeech=\"{pos}\"><Definition>x</Definition>{rels}</Synset>"
        )
    }

    /// Build the relations table from synsets that all have the member `a`.
    fn relations(synsets: &[String]) -> Result<SenseTables, String> {
        let ids: Vec<&str> = synsets
            .iter()
            .map(|s| &s[s.find("oewn-").unwrap() + 5..][..10])
            .collect();
        let entries = entry("a", "w", "n", &ids);
        tables(&entries, &synsets.concat())
    }

    fn relation_refusal(synsets: &[String]) -> String {
        match relations(synsets) {
            Ok(_) => panic!("built"),
            Err(e) => e,
        }
    }

    fn refusal(entries: &str, synsets: &str) -> String {
        match tables(entries, synsets) {
            Ok(_) => panic!("built"),
            Err(e) => e,
        }
    }

    const N1: &str = "00000001-n";

    #[test]
    fn index_line_order() {
        // Document order is the reverse of the order on the line.
        let entries = [
            entry("r", "china", "r", &["00000009-r"]),
            entry("s", "china", "s", &["00000008-s"]),
            entry("a", "china", "a", &["00000007-a", "00000008-s"]),
            entry("v", "china", "v", &["00000006-v"]),
            entry("n3", "CHINA", "n", &["00000005-n"]),
            entry("n2", "China", "n", &["00000004-n", "00000002-n"]),
            entry("n1b", "china", "n", &["00000003-n"]),
            entry("n1a", "china", "n", &["00000002-n", "00000001-n"]),
        ]
        .concat();
        let synsets = [
            synset("00000001-n", "n1a", &["one"]),
            synset("00000002-n", "n1a n2", &["two"]),
            synset("00000003-n", "n1b", &["three"]),
            synset("00000004-n", "n2", &["four"]),
            synset("00000005-n", "n3", &["five"]),
            synset("00000006-v", "v", &["six"]),
            synset("00000007-a", "a", &["seven"]),
            synset("00000008-s", "a s", &["eight"]),
            synset("00000009-r", "r", &["nine"]),
        ]
        .concat();
        let t = tables(&entries, &synsets).unwrap();
        // Nouns, verbs, adjectives, adverbs. Among the nouns the entries
        // written as the key first, in document order ("n1b" before "n1a"),
        // then "CHINA" before "China" by byte order. The adjective tie ("s"
        // before "a") keeps document order, and a repeated id is dropped.
        assert_eq!(
            t.index,
            "china\t00000003-n 00000002-n 00000001-n 00000005-n 00000004-n 00000006-v \
             00000008-s 00000007-a 00000009-r\n"
        );
        assert_eq!(t.stats.entries, 8);
        assert_eq!((t.stats.keys, t.stats.multi_form_keys), (1, 1));
        assert_eq!(t.stats.longest_line, (t.index.len() - 1, "china".into()));
    }

    #[test]
    fn keys_sort_by_their_own_bytes() {
        let entries = [
            entry("a", "Purchase Order", "n", &[N1]),
            entry("b", "purchase", "n", &[N1]),
            entry("c", "purchase-order", "n", &[N1]),
            entry("d", "Provençal", "n", &[N1]),
        ]
        .concat();
        let t = tables(&entries, &synset(N1, "d c b a", &["x"])).unwrap();
        assert_eq!(
            t.index,
            "provençal\t00000001-n\npurchase\t00000001-n\npurchase order\t00000001-n\n\
             purchase-order\t00000001-n\n"
        );
        // Members keep the order and the spelling of `members`.
        assert_eq!(
            t.synsets,
            "00000001-n\tProvençal|purchase-order|purchase|Purchase Order\n"
        );
        assert_eq!(t.stats.multiword_keys, 1);
        // Each key here has one spelling, capitalised or not.
        assert_eq!(t.stats.multi_form_keys, 0);
    }

    #[test]
    fn an_entry_and_its_synset_agree_on_the_part_of_speech() {
        // A noun entry in a verb synset would be ranked with the nouns and
        // read back as a verb.
        let entries = entry("a", "run", "n", &["00000001-v"]);
        let e = refusal(&entries, &synset("00000001-v", "a", &["x"]));
        assert!(
            e.contains("entry a") && e.contains("oewn-00000001-v"),
            "{e}"
        );
        // An adjective entry may sit in a satellite synset, and the reverse.
        for (entry_pos, id) in [("a", "00000001-s"), ("s", "00000001-a")] {
            let entries = entry("a", "big", entry_pos, &[id]);
            assert!(tables(&entries, &synset(id, "a", &["x"])).is_ok());
        }
    }

    #[test]
    fn synsets_sort_by_id_and_keep_the_first_definition() {
        let entries = [
            entry("a", "bass", "n", &["00000002-n", "00000010-n"]),
            entry("b", "bass", "n", &["00000002-n"]),
            entry("c", "Bass", "n", &["00000002-n"]),
        ]
        .concat();
        let synsets = [
            synset(
                "00000010-n",
                "a",
                &["a &lt;low&gt; voice &amp; its singer&apos;s part"],
            ),
            synset("00000002-n", "a b c", &["first", "second"]),
        ]
        .concat();
        let t = tables(&entries, &synsets).unwrap();
        // The same spelling from two entries is one member.
        assert_eq!(t.synsets, "00000002-n\tbass|Bass\n00000010-n\tbass\n");
        assert_eq!(
            t.glosses,
            "00000002-n\tfirst\n00000010-n\ta <low> voice & its singer's part\n"
        );
        assert_eq!(t.index, "bass\t00000002-n 00000010-n\n");
        assert_eq!((t.stats.synsets, t.stats.multi_definition), (2, 1));
    }

    #[test]
    fn an_entry_without_senses_is_no_key() {
        let entries = [entry("a", "kept", "n", &[N1]), entry("b", "bare", "n", &[])].concat();
        let t = tables(&entries, &synset(N1, "a", &["x"])).unwrap();
        assert_eq!(t.index, "kept\t00000001-n\n");
        assert_eq!(t.stats.entries, 1);
    }

    #[test]
    fn refuses_a_malformed_synset_id() {
        for id in [
            "0000001-n",
            "000000001-n",
            "0000000a-n",
            "00000001-x",
            "00000001n",
        ] {
            let e = refusal(
                &entry("a", "w", "n", &[id]),
                &format!("<Synset id=\"oewn-{id}\" members=\"a\" partOfSpeech=\"n\"><Definition>x</Definition></Synset>"),
            );
            assert!(e.contains(id) && e.contains("does not match"), "{e}");
        }
        let e = refusal(
            "<LexicalEntry id=\"a\"><Lemma writtenForm=\"w\" partOfSpeech=\"n\"/><Sense id=\"x\" synset=\"wn-00000001-n\"/></LexicalEntry>",
            "<Synset id=\"wn-00000001-n\" members=\"a\" partOfSpeech=\"n\"><Definition>x</Definition></Synset>",
        );
        assert!(
            e.contains("wn-00000001-n") && e.contains("does not match"),
            "{e}"
        );
    }

    #[test]
    fn refuses_an_id_letter_that_differs_from_the_part_of_speech() {
        let e = refusal(
            &entry("a", "w", "n", &[N1]),
            "<Synset id=\"oewn-00000001-n\" members=\"a\" partOfSpeech=\"v\"><Definition>x</Definition></Synset>",
        );
        assert!(
            e.contains("oewn-00000001-n") && e.contains("partOfSpeech \"v\""),
            "{e}"
        );
    }

    #[test]
    fn refuses_a_repeated_id() {
        let e = refusal(
            &entry("a", "w", "n", &[N1]),
            &[synset(N1, "a", &["x"]), synset(N1, "a", &["y"])].concat(),
        );
        assert!(e.contains("oewn-00000001-n occurs twice"), "{e}");
        let e = refusal(
            &[entry("a", "w", "n", &[N1]), entry("a", "u", "n", &[N1])].concat(),
            &synset(N1, "a", &["x"]),
        );
        assert!(e.contains("entry id \"a\" occurs twice"), "{e}");
    }

    #[test]
    fn refuses_a_member_without_an_entry() {
        let e = refusal(&entry("a", "w", "n", &[N1]), &synset(N1, "a ghost", &["x"]));
        assert!(
            e.contains("oewn-00000001-n") && e.contains("\"ghost\" has no entry"),
            "{e}"
        );
    }

    #[test]
    fn refuses_a_sense_without_its_synset() {
        let e = refusal(
            &entry("a", "w", "n", &[N1, "00000002-n"]),
            &synset(N1, "a", &["x"]),
        );
        assert!(
            e.contains("entry a") && e.contains("oewn-00000002-n"),
            "{e}"
        );
        assert!(e.contains("does not exist"), "{e}");
        // A sense with no `synset` attribute points nowhere.
        let e = refusal(
            "<LexicalEntry id=\"a\"><Lemma writtenForm=\"w\" partOfSpeech=\"n\"/><Sense id=\"x\"/></LexicalEntry>",
            "",
        );
        assert!(e.contains("entry a") && e.contains("does not exist"), "{e}");
    }

    #[test]
    fn refuses_a_synset_without_members() {
        let e = refusal(&entry("a", "w", "n", &[N1]), &synset(N1, "", &["x"]));
        assert!(e.contains("oewn-00000001-n has no members"), "{e}");
        let e = refusal(
            "",
            "<Synset id=\"oewn-00000001-n\" partOfSpeech=\"n\"><Definition>x</Definition></Synset>",
        );
        assert!(e.contains("oewn-00000001-n has no members"), "{e}");
    }

    #[test]
    fn refuses_a_synset_without_a_definition() {
        let e = refusal(&entry("a", "w", "n", &[N1]), &synset(N1, "a", &[]));
        assert!(e.contains("oewn-00000001-n has no definition"), "{e}");
        let e = refusal(
            &entry("a", "w", "n", &[N1]),
            "<Synset id=\"oewn-00000001-n\" members=\"a\" partOfSpeech=\"n\"/>",
        );
        assert!(e.contains("oewn-00000001-n has no definition"), "{e}");
    }

    #[test]
    fn refuses_an_empty_first_definition() {
        for defs in [&[""][..], &["", "second"], &["  "]] {
            let e = refusal(&entry("a", "w", "n", &[N1]), &synset(N1, "a", defs));
            assert!(
                e.contains("oewn-00000001-n") && e.contains("is empty"),
                "{e}"
            );
        }
        let e = refusal(
            &entry("a", "w", "n", &[N1]),
            "<Synset id=\"oewn-00000001-n\" members=\"a\" partOfSpeech=\"n\"><Definition/></Synset>",
        );
        assert!(
            e.contains("oewn-00000001-n") && e.contains("is empty"),
            "{e}"
        );
    }

    #[test]
    fn refuses_a_gloss_with_a_tab_or_newline() {
        for gloss in ["one\ttwo", "one\ntwo", "one&#9;two", "one&#10;two"] {
            let e = refusal(&entry("a", "w", "n", &[N1]), &synset(N1, "a", &[gloss]));
            assert!(
                e.contains("oewn-00000001-n") && e.contains("tab or a newline"),
                "{e}"
            );
        }
    }

    #[test]
    fn refuses_a_written_form_the_tables_cannot_hold() {
        for (written, problem) in [
            ("", "is empty"),
            (" w", "leading or trailing whitespace"),
            ("w ", "leading or trailing whitespace"),
            ("w&#9;u", "contains a tab"),
            ("w&#10;u", "contains a tab"),
            ("w|u", "contains a tab"),
        ] {
            let e = refusal(&entry("a", written, "n", &[N1]), &synset(N1, "a", &["x"]));
            assert!(
                e.contains("entry a") && e.contains(problem),
                "{written:?}: {e}"
            );
        }
    }

    #[test]
    fn refuses_members_that_differ_from_the_senses() {
        let entries = [entry("a", "w", "n", &[N1]), entry("b", "u", "n", &[N1])].concat();
        let e = refusal(&entries, &synset(N1, "a", &["x"]));
        assert!(
            e.contains("oewn-00000001-n") && e.contains("entry b"),
            "{e}"
        );
        assert!(e.contains("is not a member"), "{e}");

        let entries = [
            entry("a", "w", "n", &[N1]),
            entry("b", "u", "n", &["00000002-n"]),
        ]
        .concat();
        let synsets = [synset(N1, "a b", &["x"]), synset("00000002-n", "b", &["y"])].concat();
        let e = refusal(&entries, &synsets);
        assert!(
            e.contains("oewn-00000001-n") && e.contains("member b"),
            "{e}"
        );
        assert!(e.contains("no sense pointing at it"), "{e}");
    }

    #[test]
    fn refuses_an_unknown_part_of_speech() {
        let e = refusal(&entry("a", "w", "c", &[N1]), &synset(N1, "a", &["x"]));
        assert!(
            e.contains("entry a") && e.contains("part of speech \"c\""),
            "{e}"
        );
    }

    const N2: &str = "00000002-n";
    const N3: &str = "00000003-n";

    #[test]
    fn relation_lines_group_by_kind_and_keep_release_order() {
        // Document order differs from line order: also, hyponym, hypernym,
        // similar, and two of a kind in the order 5 then 4.
        let synsets = [
            linked(
                N1,
                &[
                    ("also", N2),
                    ("hyponym", "00000005-n"),
                    ("hypernym", N3),
                    ("hyponym", "00000004-n"),
                    ("similar", "00000006-n"),
                    ("domain_topic", "00000007-n"),
                ],
            ),
            linked(N2, &[("also", N1)]),
            linked(N3, &[("hyponym", N1)]),
            linked("00000004-n", &[("hypernym", N1)]),
            linked("00000005-n", &[("hypernym", N1)]),
            linked("00000006-n", &[("similar", N1)]),
            linked("00000007-n", &[]),
        ];
        let t = relations(&synsets).unwrap();
        // Lines sorted by id, links of one synset in kind order, no line for
        // the synset without a kept relation.
        assert_eq!(
            t.relations,
            "00000001-n\t&00000006-n @00000003-n ~00000005-n ~00000004-n ^00000002-n\n\
             00000002-n\t^00000001-n\n\
             00000003-n\t~00000001-n\n\
             00000004-n\t@00000001-n\n\
             00000005-n\t@00000001-n\n\
             00000006-n\t&00000001-n\n"
        );
        let s = &t.stats;
        assert_eq!((s.relation_lines, s.links), (6, 10));
        assert_eq!(s.links_by_kind, [2, 3, 3, 2]);
        assert_eq!(s.most_links, (5, "00000001-n".into()));
        // Every link is a symbol and a 10-byte id.
        assert!(t.relations.lines().all(|l| l
            .split('\t')
            .nth(1)
            .unwrap()
            .split(' ')
            .all(|k| k.len() == 11)));
    }

    #[test]
    fn skipped_relation_types_are_ignored_without_checking_targets() {
        let synsets = [linked(
            N1,
            &[
                ("mero_part", "99999999-n"),
                ("attribute", ""),
                ("causes", N1),
            ],
        )];
        let t = relations(&synsets).unwrap();
        assert_eq!(t.relations, "");
        assert_eq!((t.stats.relation_lines, t.stats.links), (0, 0));
    }

    #[test]
    fn refuses_an_unknown_relation_type() {
        for kind in ["instance_hypernym", "instance_hyponym", "antonym", ""] {
            let e = relation_refusal(&[linked(N1, &[(kind, N2)]), linked(N2, &[])]);
            assert!(
                e.contains("oewn-00000001-n")
                    && e.contains(&format!("{kind:?}"))
                    && e.contains("neither kept nor known to be skipped"),
                "{e}"
            );
        }
    }

    #[test]
    fn refuses_a_relation_without_a_target() {
        let e = relation_refusal(&[linked(N1, &[("hypernym", "00000002-n")])]);
        assert!(
            e.contains("oewn-00000001-n") && e.contains("not a synset"),
            "{e}"
        );
        let e = relation_refusal(&[
            "<Synset id=\"oewn-00000001-n\" members=\"a\" partOfSpeech=\"n\"><Definition>x</Definition><SynsetRelation relType=\"similar\"/></Synset>".to_owned(),
        ]);
        assert!(
            e.contains("oewn-00000001-n") && e.contains("not a synset"),
            "{e}"
        );
    }

    #[test]
    fn refuses_a_relation_to_the_synset_itself() {
        let e = relation_refusal(&[linked(N1, &[("similar", N1)])]);
        assert!(
            e.contains("oewn-00000001-n") && e.contains("the synset itself"),
            "{e}"
        );
    }

    #[test]
    fn refuses_the_same_relation_twice() {
        let e = relation_refusal(&[
            linked(N1, &[("similar", N2), ("similar", N2)]),
            linked(N2, &[("similar", N1)]),
        ]);
        assert!(
            e.contains("oewn-00000001-n") && e.contains("occurs twice"),
            "{e}"
        );
    }

    #[test]
    fn refuses_a_relation_without_its_mirror() {
        for (kind, back) in [
            ("hypernym", "hyponym"),
            ("hyponym", "hypernym"),
            ("similar", "similar"),
            ("also", "also"),
        ] {
            // No relation back at all.
            let e = relation_refusal(&[linked(N1, &[(kind, N2)]), linked(N2, &[])]);
            assert!(
                e.contains("oewn-00000001-n")
                    && e.contains(&format!("{kind} oewn-00000002-n has no {back} back")),
                "{e}"
            );
            // The wrong kind back.
            let wrong = if kind == "also" { "similar" } else { "also" };
            let e = relation_refusal(&[linked(N1, &[(kind, N2)]), linked(N2, &[(wrong, N1)])]);
            assert!(e.contains(&format!("has no {back} back")), "{e}");
            // The mirror present is accepted.
            assert!(relations(&[linked(N1, &[(kind, N2)]), linked(N2, &[(back, N1)])]).is_ok());
        }
    }
}
