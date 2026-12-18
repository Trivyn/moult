//! The sense lookup through the public API only: senses and their order,
//! members and glosses, what is not a lemma, case, and synset ids.

#![cfg(feature = "senses")]

use moult::PartOfSpeech::{self, Adjective, Adverb, Noun, Verb};
use moult::{ParseSynsetIdError, Sense, SynsetId};

fn all(lemma: &str) -> Vec<Sense> {
    moult::senses(lemma).collect()
}

fn ids(lemma: &str) -> Vec<String> {
    moult::senses(lemma).map(|s| s.id().to_string()).collect()
}

fn members(sense: Sense) -> Vec<&'static str> {
    sense.members().collect()
}

fn count(lemma: &str, pos: PartOfSpeech) -> usize {
    all(lemma)
        .iter()
        .filter(|s| s.part_of_speech() == pos)
        .count()
}

fn by_id(id: &str) -> Sense {
    let id: SynsetId = id.parse().unwrap();
    moult::sense(id).unwrap()
}

/// The parts of speech of a lemma's senses come as blocks, in this order.
fn assert_pos_order(lemma: &str) {
    let order = |pos| {
        [Noun, Verb, Adjective, Adverb]
            .iter()
            .position(|&p| p == pos)
    };
    let found: Vec<_> = all(lemma)
        .iter()
        .map(|s| order(s.part_of_speech()))
        .collect();
    assert!(found.windows(2).all(|w| w[0] <= w[1]), "{lemma}");
}

const PURCHASE_ORDER_GLOSS: &str = "a commercial document used to request someone to supply \
     something in return for payment and providing specifications and quantities";

#[test]
fn order_has_many_senses() {
    let order = all("order");
    assert_eq!(count("order", Noun), 15);
    assert_eq!(count("order", Verb), 9);
    assert_eq!(order.len(), 24);
    assert_pos_order("order");
    assert_eq!(
        ids("order")[..3],
        ["oewn-07183274-n", "oewn-05098520-n", "oewn-13991994-n"]
    );
    assert_eq!(order[15].part_of_speech(), Verb);

    let purchase = by_id("oewn-06541210-n");
    assert!(order.contains(&purchase));
    assert_eq!(purchase.part_of_speech(), Noun);
    assert_eq!(members(purchase), ["order", "purchase order"]);
    assert_eq!(purchase.gloss(), PURCHASE_ORDER_GLOSS);
    // The senses differ: each has its own members and gloss.
    assert_eq!(members(order[0]), ["order"]);
    assert_eq!(members(order[1]), ["order", "order of magnitude"]);
    assert_ne!(order[0].gloss(), purchase.gloss());
}

#[test]
fn state_has_noun_and_verb_senses() {
    assert_eq!(ids("state")[..2], ["oewn-08671935-n", "oewn-00024900-n"]);
    assert_eq!(count("state", Noun), 8);
    assert_eq!(count("state", Verb), 3);
    assert_eq!(all("state").len(), 11);
    assert_pos_order("state");
    // Members keep WordNet's case, whatever the case of the input.
    let department = by_id("oewn-08154738-n");
    assert!(all("state").contains(&department));
    assert!(department.members().any(|m| m == "Department of State"));
    assert!(department.members().any(|m| m == "State"));
    assert!(!department.members().any(|m| m == "state"));
}

#[test]
fn port_has_senses_in_three_parts_of_speech() {
    let port = all("port");
    assert_eq!(count("port", Noun), 5);
    assert_eq!(count("port", Verb), 8);
    assert_eq!(count("port", Adjective), 1);
    assert_eq!(count("port", Adverb), 0);
    assert_eq!(port.len(), 14);
    assert_pos_order("port");
    assert_eq!(port[0].id().to_string(), "oewn-08651532-n");
    assert_eq!(members(port[0]), ["port"]);
    // An adjective satellite is an adjective.
    let last = port[13];
    assert_eq!(last.id().to_string(), "oewn-02041149-s");
    assert_eq!(last.part_of_speech(), Adjective);
    assert_eq!(last.id().part_of_speech(), Adjective);
}

#[test]
fn senses_for_keeps_one_part_of_speech() {
    let verbs: Vec<Sense> = moult::senses_for("port", Verb).collect();
    assert_eq!(verbs.len(), 8);
    assert_eq!(verbs, all("port")[5..13]);
    assert!(verbs.iter().all(|s| s.part_of_speech() == Verb));
    assert_eq!(moult::senses_for("port", Noun).count(), 5);
    assert_eq!(
        moult::senses_for("port", Adjective).collect::<Vec<_>>(),
        all("port")[13..]
    );
    assert_eq!(moult::senses_for("port", Adverb).count(), 0);
    for pos in [Noun, Verb, Adjective, Adverb] {
        assert_eq!(moult::senses_for("order", pos).count(), count("order", pos));
        assert_eq!(moult::senses_for("zzzq", pos).count(), 0);
    }
}

#[test]
fn single_sense_words() {
    assert_eq!(ids("chatbot"), ["oewn-89053030-n"]);
    assert_eq!(
        members(all("chatbot")[0]),
        ["chatbot", "chat bot", "chatterbot"]
    );
}

#[test]
fn multiword_lemmas() {
    assert_eq!(ids("purchase order"), ["oewn-06541210-n"]);
    assert_eq!(ids("staff member"), ["oewn-10664037-n"]);
    assert_eq!(members(all("staff member")[0]), ["staff member", "staffer"]);
    // A multiword member leads back to the same sense.
    assert_eq!(all("purchase order")[0], by_id("oewn-06541210-n"));
    assert!(ids("order of magnitude").contains(&"oewn-05098520-n".to_string()));
    assert!(ids("department of state").contains(&"oewn-08154738-n".to_string()));
}

#[test]
fn input_that_is_not_a_lemma_has_no_senses() {
    for input in [
        "zzzq",
        "",
        " ",
        // Inflected, padded, respaced: the whole input must be the lemma.
        "orders",
        "orderd",
        " order",
        "order ",
        "purchase  order",
        "purchase orders",
        "purchase\torder",
        "purchase ord",
        // Table syntax is not input.
        "order\t07183274-n",
        "order\n",
        "order\norder book",
        "order|purchase order",
        "07183274-n",
        "oewn-07183274-n",
        "\t",
        "\n",
        "\0",
        "order\0",
    ] {
        assert!(moult::senses(input).next().is_none(), "{input:?}");
        for pos in [Noun, Verb, Adjective, Adverb] {
            assert!(moult::senses_for(input, pos).next().is_none(), "{input:?}");
        }
    }
}

#[test]
fn lookup_ignores_case() {
    for (input, lower) in [
        ("Order", "order"),
        ("ORDER", "order"),
        ("oRdEr", "order"),
        ("Purchase Order", "purchase order"),
        ("PURCHASE ORDER", "purchase order"),
        ("Department Of State", "department of state"),
    ] {
        assert!(!all(lower).is_empty(), "{lower}");
        assert_eq!(all(input), all(lower), "{input}");
    }
    // A capital in the input changes nothing.
    for input in ["china", "China", "CHINA"] {
        assert_eq!(ids(input), ["oewn-03021863-n", "oewn-03022147-n"]);
    }
}

#[test]
fn non_ascii_and_long_lemmas() {
    let lower = all("provençal");
    assert!(!lower.is_empty());
    assert_eq!(all("PROVENÇAL"), lower);
    assert_eq!(all("Provençal"), lower);
    assert!(lower[0].members().any(|m| m == "Provençal"));
    // Longer than the 64 bytes a key takes on the stack.
    let long = "a".repeat(65);
    assert!(moult::senses(&long).next().is_none());
    assert!(moult::senses(&"É".repeat(5000)).next().is_none());
}

#[test]
fn a_sense_lists_the_looked_up_lemma() {
    for lemma in [
        "order",
        "state",
        "port",
        "chatbot",
        "purchase order",
        "china",
    ] {
        for sense in all(lemma) {
            assert!(
                sense.members().any(|m| m.to_lowercase() == lemma),
                "{lemma} {sense:?}"
            );
            assert!(!sense.gloss().is_empty(), "{sense:?}");
        }
    }
}

#[test]
fn every_member_finds_the_sense_again() {
    for lemma in ["order", "state", "port", "chatbot", "staff member"] {
        for sense in all(lemma) {
            for member in sense.members() {
                assert!(all(member).contains(&sense), "{member} {sense:?}");
            }
        }
    }
}

#[test]
fn ids_round_trip() {
    for lemma in [
        "order",
        "state",
        "port",
        "chatbot",
        "purchase order",
        "provençal",
    ] {
        for sense in all(lemma) {
            let id = sense.id();
            assert_eq!(moult::sense(id), Some(sense), "{id}");
            assert_eq!(id.to_string().parse::<SynsetId>(), Ok(id));
            assert_eq!(moult::sense(id).unwrap().gloss(), sense.gloss());
        }
    }
    let id: SynsetId = "oewn-07183274-n".parse().unwrap();
    assert_eq!(id.to_string(), "oewn-07183274-n");
    assert_eq!(id.part_of_speech(), Noun);
    assert_eq!(moult::sense(id), Some(all("order")[0]));
}

#[test]
fn a_well_formed_id_wordnet_lacks_parses_and_resolves_to_nothing() {
    for text in [
        "oewn-99999999-n",
        "oewn-00000000-n",
        // A synset of another part of speech than the one the id states.
        "oewn-07183274-v",
        "oewn-07183274-r",
    ] {
        let id: SynsetId = text.parse().unwrap();
        assert_eq!(id.to_string(), text);
        assert_eq!(moult::sense(id), None, "{text}");
    }
}

#[test]
fn malformed_ids_do_not_parse() {
    for text in [
        "",
        "oewn-",
        "07183274-n",
        "oewn-7183274-n",
        "oewn-007183274-n",
        "oewn-07183274-x",
        "oewn-07183274-",
        "oewn-07183274",
        "oewn-07183274n",
        "oewn07183274-n",
        "OEWN-07183274-N",
        "OEWN-07183274-n",
        "oewn-07183274-N",
        "oewn-07183274-n ",
        " oewn-07183274-n",
        "oewn-07183274-n\n",
        "ewn-07183274-n",
        "wn-07183274-n",
        "oewn-0718327\u{ff14}-n",
        "oewn-+7183274-n",
        "oewn--7183274-n",
        "oewn-0718 274-n",
        "oewn-07183274-nn",
        "oewn-oewn-07183274-n",
        "order",
    ] {
        assert_eq!(
            text.parse::<SynsetId>(),
            Err(ParseSynsetIdError),
            "{text:?}"
        );
    }
    assert!(!ParseSynsetIdError.to_string().is_empty());
}

#[test]
fn ids_compare_hash_and_print() {
    use std::collections::{BTreeSet, HashSet};
    let order = all("order");
    let hashed: HashSet<SynsetId> = order.iter().map(Sense::id).collect();
    let sorted: BTreeSet<SynsetId> = order.iter().map(Sense::id).collect();
    assert_eq!(hashed.len(), order.len());
    assert_eq!(sorted.len(), order.len());
    let (a, b): (SynsetId, SynsetId) = (
        "oewn-00000001-n".parse().unwrap(),
        "oewn-00000002-a".parse().unwrap(),
    );
    assert!(a < b);
    assert_eq!(format!("{a:?}"), "SynsetId(\"oewn-00000001-n\")");
}

#[test]
fn the_edition_is_the_pinned_one() {
    assert_eq!(moult::WORDNET_EDITION, "2026");
}

#[test]
fn inflected_input_composes_with_the_lemma_functions() {
    assert!(moult::senses("orders").next().is_none());
    let lemma = moult::lemmas_for("orders", Noun).first().unwrap();
    assert_eq!((lemma.text, lemma.pos), ("order", Noun));
    assert_eq!(
        moult::senses_for(lemma.text, lemma.pos).collect::<Vec<_>>(),
        moult::senses_for("order", Noun).collect::<Vec<_>>()
    );
    assert_eq!(moult::senses_for(lemma.text, lemma.pos).count(), 15);

    let verb = moult::lemmas_for("ordered", Verb).first().unwrap();
    assert_eq!(moult::senses_for(verb.text, verb.pos).count(), 9);

    let phrase = moult::singularize_phrase("purchase orders");
    assert_eq!(phrase, "purchase order");
    assert_eq!(ids(&phrase), ["oewn-06541210-n"]);
}

#[test]
fn debug_output_has_the_id_and_members_but_not_the_gloss() {
    let sense = by_id("oewn-06541210-n");
    let text = format!("{sense:?}");
    assert!(text.contains("oewn-06541210-n"), "{text}");
    assert!(text.contains("\"purchase order\""), "{text}");
    assert!(!text.contains("commercial document"), "{text}");
    assert!(!text.contains(sense.gloss()), "{text}");

    let list = format!("{:?}", moult::senses("purchase order"));
    assert!(list.contains("oewn-06541210-n"), "{list}");
    assert!(!list.contains("commercial document"), "{list}");
    assert_eq!(
        format!("{:?}", sense.members()),
        "[\"order\", \"purchase order\"]"
    );
    assert_eq!(format!("{:?}", moult::senses("zzzq")), "[]");
}

#[test]
fn iterators_are_cloneable_fused_and_bounded() {
    let mut senses = moult::senses("port");
    let (lower, upper) = senses.size_hint();
    assert!(lower <= 14 && upper == Some(14), "{lower} {upper:?}");
    let copy = senses.clone();
    assert_eq!(senses.by_ref().count(), 14);
    assert_eq!(copy.count(), 14);
    assert!(senses.next().is_none() && senses.next().is_none());
    assert_eq!(senses.size_hint(), (0, Some(0)));

    // The bound counts the ids not yet read, whatever the part of speech:
    // five nouns come before the first verb, and seven verbs and the
    // adjective after it.
    let mut verbs = moult::senses_for("port", Verb);
    assert_eq!(verbs.size_hint(), (0, Some(14)));
    assert_eq!(verbs.next().unwrap().part_of_speech(), Verb);
    assert_eq!(verbs.size_hint(), (0, Some(8)));
    assert_eq!(verbs.count(), 7);
    assert_eq!(moult::senses("qwzzx").size_hint(), (0, Some(0)));
    assert_eq!(moult::senses_for("qwzzx", Noun).size_hint(), (0, Some(0)));

    let chatbot = all("chatbot")[0];
    let mut members = chatbot.members();
    assert_eq!(members.next_back(), Some("chatterbot"));
    assert_eq!(members.next(), Some("chatbot"));
    assert_eq!(members.clone().collect::<Vec<_>>(), ["chat bot"]);
    assert_eq!(members.next(), Some("chat bot"));
    assert!(members.next().is_none() && members.next_back().is_none());
}
