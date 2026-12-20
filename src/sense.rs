//! The sense lookup: the WordNet synsets a lemma belongs to, read from the
//! generated sense tables.

use core::fmt;
use core::iter::FusedIterator;
use core::str::FromStr;

use crate::case::Lower;
use crate::data;
use crate::lookup::value;
use crate::pos::PartOfSpeech;

/// The edition of Open English WordNet the senses come from.
///
/// A [`SynsetId`] names a synset of this edition. Store the edition next to a
/// stored id to tell when the two may have drifted apart: a release of this
/// crate that moves to another edition can drop a synset, change its members
/// or edit its gloss (see [`sense`]).
///
/// ```
/// assert_eq!(moult::WORDNET_EDITION, "2026");
/// ```
pub const WORDNET_EDITION: &str = data::EDITION;

/// What every id starts with, as WordNet writes it.
const PREFIX: &str = "oewn-";

/// The length of an id as the tables write it, without the prefix: eight
/// digits, `-` and the part-of-speech letter ("07183274-n").
const KEY_LEN: usize = 10;

/// The length of an id as WordNet writes it ("oewn-07183274-n").
const TEXT_LEN: usize = PREFIX.len() + KEY_LEN;

/// Identifies a WordNet synset, and so one [`Sense`].
///
/// It displays as Open English WordNet writes it, "oewn-07183274-n": the
/// prefix `oewn-`, eight digits, `-`, and a letter for the part of speech (`n`
/// noun, `v` verb, `a` adjective, `s` adjective satellite, `r` adverb). It
/// parses back from exactly that text and nothing else: no surrounding
/// whitespace, no upper case, no other prefix.
///
/// An id is made to be stored: write it with [`Display`](fmt::Display), read
/// it with [`str::parse`], and resolve it with [`sense`]. Parsing checks the
/// shape only. A well-formed id that the pinned edition
/// ([`WORDNET_EDITION`]) does not contain parses, and [`sense`] returns `None`
/// for it.
///
/// ```
/// use moult::{PartOfSpeech, SynsetId};
/// let id: SynsetId = "oewn-07183274-n".parse().unwrap();
/// assert_eq!(id.to_string(), "oewn-07183274-n");
/// assert_eq!(id.part_of_speech(), PartOfSpeech::Noun);
/// assert!(moult::sense(id).is_some());
/// assert!("07183274-n".parse::<SynsetId>().is_err());
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SynsetId {
    /// The eight digits, as a number below 100,000,000.
    offset: u32,
    /// The part-of-speech letter: one of `n`, `v`, `a`, `s`, `r`.
    letter: u8,
}

impl SynsetId {
    /// The part of speech of the synset. An adjective satellite (an id ending
    /// in `s`) is an [`Adjective`](PartOfSpeech::Adjective).
    pub fn part_of_speech(&self) -> PartOfSpeech {
        match self.letter {
            b'n' => PartOfSpeech::Noun,
            b'v' => PartOfSpeech::Verb,
            b'r' => PartOfSpeech::Adverb,
            _ => PartOfSpeech::Adjective,
        }
    }

    /// The id written as the tables write it ("07183274-n"), or `None` when
    /// `key` is not exactly that shape.
    fn from_key(key: &str) -> Option<SynsetId> {
        let (digits, letter) = match key.as_bytes() {
            [digits @ .., b'-', letter] if digits.len() == KEY_LEN - 2 => (digits, *letter),
            _ => return None,
        };
        if !matches!(letter, b'n' | b'v' | b'a' | b's' | b'r') {
            return None;
        }
        let mut offset = 0;
        for &digit in digits {
            if !digit.is_ascii_digit() {
                return None;
            }
            offset = offset * 10 + u32::from(digit - b'0');
        }
        Some(SynsetId { offset, letter })
    }

    /// The id as WordNet writes it ("oewn-07183274-n"), on the stack.
    fn text(self) -> Text {
        let mut bytes = [b'0'; TEXT_LEN];
        for (dst, src) in bytes.iter_mut().zip(PREFIX.bytes()) {
            *dst = src;
        }
        let mut rest = self.offset;
        for digit in bytes.iter_mut().skip(PREFIX.len()).take(KEY_LEN - 2).rev() {
            // `rest % 10` is below ten, so the cast keeps it.
            *digit = b'0' + (rest % 10) as u8;
            rest /= 10;
        }
        bytes[TEXT_LEN - 2] = b'-';
        bytes[TEXT_LEN - 1] = self.letter;
        Text(bytes)
    }
}

/// The written form of a [`SynsetId`]: ASCII, so always a string.
struct Text([u8; TEXT_LEN]);

impl Text {
    /// The whole id ("oewn-07183274-n").
    fn as_str(&self) -> &str {
        // The bytes are ASCII, so this never fails.
        core::str::from_utf8(&self.0).unwrap_or_default()
    }

    /// The id as the tables write it, without the prefix ("07183274-n").
    fn key(&self) -> &str {
        self.as_str().get(PREFIX.len()..).unwrap_or_default()
    }
}

impl fmt::Display for SynsetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.text().as_str())
    }
}

impl fmt::Debug for SynsetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("SynsetId")
            .field(&self.text().as_str())
            .finish()
    }
}

impl FromStr for SynsetId {
    type Err = ParseSynsetIdError;

    fn from_str(s: &str) -> Result<SynsetId, ParseSynsetIdError> {
        s.strip_prefix(PREFIX)
            .and_then(SynsetId::from_key)
            .ok_or(ParseSynsetIdError)
    }
}

/// The error of parsing a [`SynsetId`] from text that is not `oewn-`, eight
/// digits, `-` and one of the letters `n`, `v`, `a`, `s`, `r`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ParseSynsetIdError;

impl fmt::Display for ParseSynsetIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid synset id")
    }
}

/// One sense of a word: a WordNet synset, the set of lemmas that share one
/// meaning.
///
/// A sense has an id, a part of speech, a gloss and its member lemmas. The
/// members are the synonyms of one another in this sense; a sense found by
/// [`senses`] has the looked-up lemma among them. Members and gloss are
/// WordNet's text, unchanged and in WordNet's case.
///
/// ```
/// let id = "oewn-06541210-n".parse().unwrap();
/// let sense = moult::sense(id).unwrap();
/// assert_eq!(sense.id(), id);
/// assert_eq!(sense.part_of_speech(), moult::PartOfSpeech::Noun);
/// assert_eq!(sense.members().collect::<Vec<_>>(), ["order", "purchase order"]);
/// assert!(sense.gloss().starts_with("a commercial document"));
/// ```
///
/// Two senses are equal when they are the same synset. The
/// [`Debug`](fmt::Debug) output shows the id and the members, not the gloss.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Sense {
    id: SynsetId,
    /// The members as the table writes them, separated by `|`.
    members: &'static str,
}

impl Sense {
    /// The id of the synset, which [`sense`] resolves back to this sense.
    pub fn id(&self) -> SynsetId {
        self.id
    }

    /// The part of speech of the sense. An adjective satellite is an
    /// [`Adjective`](PartOfSpeech::Adjective).
    pub fn part_of_speech(&self) -> PartOfSpeech {
        self.id.part_of_speech()
    }

    /// The lemmas of the synset, as WordNet writes them and in WordNet's
    /// order. A member may be several words ("purchase order") and keeps
    /// WordNet's case ("Department of State"), whatever the case of the
    /// looked-up word. There is at least one, and no spelling comes twice.
    ///
    /// Each member, lower-cased or not, is a lemma [`senses`] finds this sense
    /// under.
    pub fn members(&self) -> SenseMembers {
        SenseMembers(self.members.split('|'))
    }

    /// The gloss: the definition WordNet gives the synset, unchanged. When
    /// WordNet gives several definitions, this is the first.
    ///
    /// The gloss is looked up on each call, without allocating. The glosses
    /// are a table of their own, and a program that never calls this function
    /// does not link it (see [Senses](crate#senses)).
    pub fn gloss(&self) -> &'static str {
        // Every synset has a gloss: the two tables have the same ids.
        value(data::GLOSSES, self.id.text().key()).unwrap_or_default()
    }

    /// The senses one WordNet relation away from this one, each with the
    /// [`Relation`] that leads to it.
    ///
    /// The relations are those WordNet states between synsets, and only four
    /// kinds are read: similar, hypernym, hyponym and also-see. One step only:
    /// a hypernym's own hypernym is not here, and comes from calling this
    /// function on the hypernym. A sense without such relations gives nothing.
    ///
    /// The order is fixed: the [similar](Relation::Similar) senses, then the
    /// [hypernyms](Relation::Hypernym), the [hyponyms](Relation::Hyponym) and
    /// the [also-see](Relation::AlsoSee) senses, and within a kind the order
    /// WordNet lists them in. It is not a ranking. No sense comes twice under
    /// one relation, and a sense is never related to itself. A sense can come
    /// under two relations: WordNet has a few pairs of verb senses that are
    /// similar and are also hypernym and hyponym of each other.
    ///
    /// Each related sense is a [`Sense`] like any other, and [`sense`]
    /// resolves its id to the same value. It is another synset than this
    /// one: its members are synonyms of one another in its own meaning, not
    /// in this sense's. A word can still be a member of both ("respire" is a
    /// member of a sense of "breathe" and of the senses similar to it).
    ///
    /// ```
    /// use moult::PartOfSpeech::Noun;
    /// use moult::Relation::{Hypernym, Hyponym};
    /// let customer = moult::senses_for("customer", Noun).next().unwrap();
    /// assert_eq!(customer.members().collect::<Vec<_>>(), ["customer", "client"]);
    ///
    /// let related: Vec<_> = customer.related().collect();
    /// assert_eq!(related[0].relation, Hypernym);
    /// assert_eq!(related[0].sense.members().collect::<Vec<_>>(), ["consumer"]);
    /// assert!(related[1..].iter().all(|r| r.relation == Hyponym));
    /// assert_eq!(
    ///     related[1].sense.members().collect::<Vec<_>>(),
    ///     ["buyer", "purchaser", "emptor", "vendee"]
    /// );
    /// ```
    ///
    /// The relations are looked up on each call, without allocating; each
    /// related sense is then looked up as the iterator reaches it. The
    /// relations are a table of their own, and a program that never calls this
    /// function does not link it (see [Senses](crate#senses)).
    pub fn related(&self) -> RelatedSenses {
        let links = value(data::SENSE_RELATIONS, self.id.text().key()).unwrap_or_default();
        RelatedSenses { links }
    }
}

impl fmt::Debug for Sense {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Not the gloss: reading it would link the gloss table into every
        // program that formats a sense.
        f.debug_struct("Sense")
            .field("id", &self.id)
            .field("members", &self.members())
            .finish()
    }
}

/// The members of a [`Sense`], from [`Sense::members`]: an iterator of
/// lemmas as WordNet writes them, in WordNet's order.
#[derive(Clone)]
pub struct SenseMembers(core::str::Split<'static, char>);

impl Iterator for SenseMembers {
    type Item = &'static str;

    fn next(&mut self) -> Option<&'static str> {
        self.0.next()
    }
}

impl DoubleEndedIterator for SenseMembers {
    fn next_back(&mut self) -> Option<&'static str> {
        self.0.next_back()
    }
}

impl FusedIterator for SenseMembers {}

impl fmt::Debug for SenseMembers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

/// How a related sense stands to the sense it was reached from: the kind of a
/// WordNet relation between two synsets.
///
/// These are the kinds [`Sense::related`] reads, in the order it yields them.
/// WordNet has other relations (part and whole, topic, cause, antonyms between
/// words); they are not read. A later release may add kinds, so a `match` on
/// a relation needs a wildcard arm.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum Relation {
    /// The related sense is close in meaning but is another synset, so
    /// WordNet does not give its members as synonyms of this sense's.
    /// WordNet states this between an adjective and the adjectives grouped
    /// around it ("large": "ample", "bulky", "enormous"), and between verbs
    /// ("breathe": "respire"). It holds both ways.
    Similar,
    /// The related sense is broader: this sense is a kind of it ("customer":
    /// "consumer"). Nouns and verbs have hypernyms. A named thing has its
    /// class as a hypernym too ("Department of State": "executive
    /// department"); the pinned edition has no relation of its own for
    /// instances.
    Hypernym,
    /// The related sense is narrower: it is a kind of this sense ("customer":
    /// "buyer", "patron", "shopper"). The reverse of
    /// [`Hypernym`](Relation::Hypernym): a sense is a hyponym of each of its
    /// hypernyms.
    Hyponym,
    /// WordNet points from this sense to the related one as worth reading
    /// too ("large": "considerable", "tall"). Nearly all are between
    /// adjectives. It holds both ways.
    AlsoSee,
}

impl Relation {
    /// The relation a link of the table starts with: WordNet's pointer
    /// symbols.
    fn from_symbol(symbol: u8) -> Option<Relation> {
        match symbol {
            b'&' => Some(Relation::Similar),
            b'@' => Some(Relation::Hypernym),
            b'~' => Some(Relation::Hyponym),
            b'^' => Some(Relation::AlsoSee),
            _ => None,
        }
    }
}

/// A sense one relation away from another, from [`Sense::related`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RelatedSense {
    /// How [`sense`](RelatedSense::sense) stands to the sense it was reached
    /// from: [`Hypernym`](Relation::Hypernym) when it is the broader one.
    pub relation: Relation,
    /// The related sense.
    pub sense: Sense,
}

/// The senses related to a [`Sense`], from [`Sense::related`]: an iterator of
/// [`RelatedSense`] in the order set out there. It borrows from the tables
/// and looks each sense up as it is asked for, without allocating.
#[derive(Clone)]
pub struct RelatedSenses {
    /// The links not yet yielded, as the table writes them: a symbol and an
    /// id each, separated by spaces.
    links: &'static str,
}

impl Iterator for RelatedSenses {
    type Item = RelatedSense;

    fn next(&mut self) -> Option<RelatedSense> {
        while !self.links.is_empty() {
            let (link, rest) = self.links.split_once(' ').unwrap_or((self.links, ""));
            self.links = rest;
            // The symbol is one ASCII byte, so the id starts at byte 1.
            let related = link.bytes().next().and_then(|symbol| {
                let relation = Relation::from_symbol(symbol)?;
                let key = link.get(1..)?;
                let id = SynsetId::from_key(key)?;
                let members = value(data::SYNSETS, key)?;
                let sense = Sense { id, members };
                Some(RelatedSense { relation, sense })
            });
            if related.is_some() {
                return related;
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        // At most one sense per link left: a symbol, an id and a space each.
        (0, Some((self.links.len() + 1) / (KEY_LEN + 2)))
    }
}

impl FusedIterator for RelatedSenses {}

impl fmt::Debug for RelatedSenses {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

/// The senses of one lemma, from [`senses`] and [`senses_for`]: an iterator of
/// [`Sense`] in the order set out in the [crate documentation](crate#senses).
/// It is empty for input that is not a lemma WordNet lists. It borrows from
/// the tables and looks each sense up as it is asked for, without allocating.
#[derive(Clone)]
pub struct Senses {
    /// The ids not yet yielded, as the index writes them, separated by spaces.
    ids: &'static str,
    /// The only part of speech wanted, if any.
    only: Option<PartOfSpeech>,
}

impl Iterator for Senses {
    type Item = Sense;

    fn next(&mut self) -> Option<Sense> {
        while !self.ids.is_empty() {
            let (key, rest) = self.ids.split_once(' ').unwrap_or((self.ids, ""));
            self.ids = rest;
            let wanted = |id: &SynsetId| self.only.map_or(true, |pos| id.part_of_speech() == pos);
            let sense = SynsetId::from_key(key).filter(wanted).and_then(|id| {
                let members = value(data::SYNSETS, key)?;
                Some(Sense { id, members })
            });
            if sense.is_some() {
                return sense;
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        // At most one sense per id left; a part of speech may leave none.
        (0, Some((self.ids.len() + 1) / (KEY_LEN + 1)))
    }
}

impl FusedIterator for Senses {}

impl fmt::Debug for Senses {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

/// The ids of `lemma` in the index, as [`Senses`] for `only` or for every part
/// of speech.
fn lookup(lemma: &str, only: Option<PartOfSpeech>) -> Senses {
    let key = Lower::new(lemma);
    let ids = value(data::SENSE_INDEX, key.as_str()).unwrap_or_default();
    Senses { ids, only }
}

/// Every sense of `lemma`, in each part of speech.
///
/// The whole input is matched against the lemmas of Open English WordNet,
/// case-insensitively. A lemma may be several words ("purchase order"). The
/// input is never trimmed, split, inflected or lemmatized, and nothing is
/// guessed: "orders", " order" and "purchase  order" with two spaces are not
/// lemmas, and they have no senses, like a word WordNet does not contain. For
/// inflected input, find the lemma first with [`lemmas_for`](crate::lemmas_for)
/// or [`singularize_phrase`](crate::singularize_phrase); see
/// [Senses](crate#senses).
///
/// The senses come in WordNet's order: the noun senses, then the verb,
/// adjective and adverb senses, each as WordNet orders them for the lemma.
/// That is not a frequency ranking. Each sense has the looked-up lemma among
/// its [members](Sense::members), in WordNet's case.
///
/// Looking a lemma up allocates nothing, unless it is not ASCII or is longer
/// than 64 bytes; then its lower-cased key is allocated.
///
/// ```
/// let port: Vec<_> = moult::senses("port").collect();
/// assert_eq!(port.len(), 14);
/// assert_eq!(port[0].id().to_string(), "oewn-08651532-n");
/// assert!(port[1].members().any(|m| m == "port wine"));
///
/// let order = moult::senses("Purchase Order").next().unwrap();
/// assert_eq!(order.members().collect::<Vec<_>>(), ["order", "purchase order"]);
///
/// assert!(moult::senses("orders").next().is_none());
/// assert!(moult::senses("qwzzx").next().is_none());
/// ```
pub fn senses(lemma: &str) -> Senses {
    lookup(lemma, None)
}

/// The senses of `lemma` as one part of speech, in the order of [`senses`].
///
/// [`PartOfSpeech::Adjective`] covers WordNet's adjectives and its adjective
/// satellites. The input is matched as in [`senses`].
///
/// ```
/// use moult::PartOfSpeech::{Adjective, Adverb, Verb};
/// assert_eq!(moult::senses_for("port", Verb).count(), 8);
/// assert_eq!(moult::senses_for("port", Adjective).count(), 1);
/// assert_eq!(moult::senses_for("port", Adverb).count(), 0);
/// ```
pub fn senses_for(lemma: &str, pos: PartOfSpeech) -> Senses {
    lookup(lemma, Some(pos))
}

/// The sense `id` names, or `None` when the pinned edition of WordNet
/// ([`WORDNET_EDITION`]) has no such synset.
///
/// This resolves a stored id. Within one edition an id always gives the same
/// sense. A release of this crate that moves to another edition of WordNet
/// can change what a stored id gives: the synset can be gone (`None`), can
/// have gained or lost members, or can have an edited gloss.
///
/// The lookup allocates nothing.
///
/// ```
/// use moult::SynsetId;
/// let first = moult::senses("order").next().unwrap();
/// let stored = first.id().to_string();
/// assert_eq!(stored, "oewn-07183274-n");
/// let id: SynsetId = stored.parse().unwrap();
/// assert_eq!(moult::sense(id), Some(first));
///
/// let absent: SynsetId = "oewn-99999999-n".parse().unwrap();
/// assert_eq!(moult::sense(absent), None);
/// ```
pub fn sense(id: SynsetId) -> Option<Sense> {
    let members = value(data::SYNSETS, id.text().key())?;
    Some(Sense { id, members })
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use std::string::ToString;

    #[test]
    fn id_text_and_key_round_trip() {
        for key in ["00000000-n", "07183274-n", "99999999-r", "02041149-s"] {
            let id = SynsetId::from_key(key).unwrap();
            assert_eq!(id.text().key(), key);
            assert_eq!(id.to_string(), std::format!("oewn-{key}"));
            assert_eq!(id.to_string().parse(), Ok(id));
        }
    }

    #[test]
    fn keys_of_any_other_shape_are_refused() {
        for key in [
            "",
            "-n",
            "7183274-n",
            "007183274-n",
            "07183274n",
            "07183274-",
            "07183274-x",
            "07183274-N",
            "07183274_n",
            "0718327a-n",
            "+7183274-n",
            "0718327\u{ff14}-n",
            "oewn-07183274-n",
        ] {
            assert_eq!(SynsetId::from_key(key), None, "{key:?}");
        }
    }

    #[test]
    fn ids_order_as_the_tables_do() {
        let ids = [
            "00001740-a",
            "00001740-n",
            "00001740-r",
            "00001740-v",
            "00001837-r",
        ]
        .map(|key| SynsetId::from_key(key).unwrap());
        assert!(ids.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn display_honours_width() {
        let id = SynsetId::from_key("07183274-n").unwrap();
        assert_eq!(std::format!("{id:>17}|"), "  oewn-07183274-n|");
        assert_eq!(std::format!("{id:?}"), "SynsetId(\"oewn-07183274-n\")");
    }
}
