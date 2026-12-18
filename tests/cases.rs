//! The acceptance cases: words that hand-written suffix rules get wrong in
//! one direction or the other. Words with two right answers ("leaves": leaf
//! or leave; "axes": axis, ax or axe) are here only because the crate states
//! a policy for them (src/policy.rs): the common modern reading wins, and a
//! word with no clear reading is left unchanged.

use moult::PartOfSpeech::{self, Adjective, Adverb, Noun, Verb};
use std::borrow::Cow;

const SINGULAR: &[(&str, &str)] = &[
    // Words added in the 2026 edition; a removed word is no longer a noun.
    ("chatbots", "chatbot"),
    ("ebooks", "ebook"),
    ("audiobooks", "audiobook"),
    ("troponomies", "troponomies"),
    // Regular plurals.
    ("territories", "territory"),
    ("boxes", "box"),
    ("glasses", "glass"),
    ("quizzes", "quiz"),
    ("metrics", "metric"),
    ("statuses", "status"),
    ("buses", "bus"),
    ("heroes", "hero"),
    ("potatoes", "potato"),
    ("toes", "toe"),
    ("wolves", "wolf"),
    ("knives", "knife"),
    // "-ies" after "ie" stems, and "-ves" that is not "-f"/"-fe".
    ("cookies", "cookie"),
    ("zombies", "zombie"),
    ("calories", "calorie"),
    ("waves", "wave"),
    ("caves", "cave"),
    ("drives", "drive"),
    ("curves", "curve"),
    // Endings a rule mistakes for an irregular plural.
    ("police", "police"),
    ("slices", "slice"),
    ("quotas", "quota"),
    ("quota", "quota"),
    ("deltas", "delta"),
    // Irregular forms.
    ("mice", "mouse"),
    ("people", "person"),
    ("criteria", "criterion"),
    ("indices", "index"),
    ("matrices", "matrix"),
    ("crises", "crisis"),
    ("analyses", "analysis"),
    // Already singular, though they end in "s".
    ("gas", "gas"),
    ("lens", "lens"),
    ("bus", "bus"),
    ("analysis", "analysis"),
    ("status", "status"),
    // Invariant and mass nouns.
    ("data", "data"),
    ("news", "news"),
    ("series", "series"),
    ("species", "species"),
    ("sheep", "sheep"),
    ("logistics", "logistics"),
    ("physics", "physics"),
    // Case is kept.
    ("Territories", "Territory"),
    ("ISBN", "ISBN"),
    ("ISBNs", "ISBN"),
    ("IDs", "ID"),
    // Words with two readings, settled by policy.
    ("leaves", "leaf"),
    ("axes", "axis"),
    ("corpses", "corpse"),
    ("senses", "sense"),
    ("busses", "bus"),
    ("Kansas", "Kansas"),
    // Compounds of man and Greek nouns in -sis.
    ("policemen", "policeman"),
    ("women", "woman"),
    ("mitoses", "mitosis"),
    // Case survives past the changed part of the word.
    ("Mothers-in-Law", "Mother-in-Law"),
    // The default mode never guesses: a word no dictionary-checked step
    // resolves is unchanged. The refused words below are also refused by the
    // opt-in fallback (tests/guess.rs).
    ("backwards", "backwards"),
    ("afterwards", "afterwards"),
    ("themselves", "themselves"),
    ("superspecies", "superspecies"),
    ("subseries", "subseries"),
    ("facies", "facies"),
    ("biomechanics", "biomechanics"),
    ("tholos", "tholos"),
    ("xyrichthys", "xyrichthys"),
    ("agaricales", "agaricales"),
    ("moses", "moses"),
    ("ulysses", "ulysses"),
    ("kubernetes", "kubernetes"),
    ("Kubernetes", "Kubernetes"),
    ("laches", "laches"),
    ("abies", "abies"),
    ("colluvies", "colluvies"),
    ("hirsuties", "hirsuties"),
    ("natchitoches", "natchitoches"),
    ("lichenes", "lichenes"),
    ("albanenses", "albanenses"),
    // One character is never inflected.
    ("s", "s"),
    ("a", "a"),
    // Words WordNet lists only as adverbs, adjectives or verbs are known:
    // the unknown-word fallback must not strip their `s`.
    ("perhaps", "perhaps"),
    ("sometimes", "sometimes"),
    ("besides", "besides"),
    ("indoors", "indoors"),
    ("afterwards", "afterwards"),
    ("midships", "midships"),
    ("always", "always"),
    ("overseas", "overseas"),
    // A -chs plural of a /k/ noun reduces by the checked -s rule.
    ("stomachs", "stomach"),
    ("monarchs", "monarch"),
    ("epochs", "epoch"),
    // Plurals WordNet does not list stay unchanged without the opt-in guess;
    // tests/guess.rs shows what `guess_unknown(true)` does with them.
    ("microservices", "microservices"),
    ("namespaces", "namespaces"),
    ("webhooks", "webhooks"),
    // Compounds whose last part is a noun: the opt-in guess strips them to a
    // non-word, the default leaves them alone.
    ("afterhours", "afterhours"),
    ("belowstairs", "belowstairs"),
    // Plurals that dictionary-checked rules reduce.
    ("endpoints", "endpoint"),
    ("workflows", "workflow"),
    ("widgets", "widget"),
    // "elap" is no word, so even the opt-in guess leaves these alone.
    ("elaps", "elaps"),
    ("custodes", "custodes"),
    // WordNet lists "alas" only as an interjection: no rule reduces it.
    ("alas", "alas"),
    // WordNet lists these as other parts of speech, yet they are noun plurals.
    ("bats", "bat"),
    ("nuts", "nut"),
    ("tops", "top"),
];

const THIRD_PERSON: &[(&str, &str)] = &[
    // Verbs added in the 2026 edition.
    ("mog", "mogs"),
    ("rizz", "rizzes"),
    ("reacquaint", "reacquaints"),
    // Hyphenated verbs that end in a particle inflect their first element.
    ("log-in", "logs-in"),
    ("matt-up", "matts-up"),
    ("white-out", "whites-out"),
    ("LOG-IN", "LOGS-IN"),
    // Sibilants take -es.
    ("pass", "passes"),
    ("fix", "fixes"),
    ("buzz", "buzzes"),
    ("watch", "watches"),
    ("wash", "washes"),
    // Consonant + o is classified by policy; vowel + o takes -s.
    ("go", "goes"),
    ("do", "does"),
    ("undergo", "undergoes"),
    ("echo", "echoes"),
    ("veto", "vetoes"),
    ("torpedo", "torpedoes"),
    ("zero", "zeroes"),
    ("boo", "boos"),
    ("woo", "woos"),
    ("radio", "radios"),
    ("tattoo", "tattoos"),
    ("shampoo", "shampoos"),
    ("demo", "demos"),
    ("solo", "solos"),
    ("tango", "tangos"),
    // Only consonant + y becomes -ies; other ordinary verbs take -s.
    ("carry", "carries"),
    ("play", "plays"),
    ("obey", "obeys"),
    ("live", "lives"),
    ("belong", "belongs"),
    ("take", "takes"),
    // Listed doubling, with regular controls.
    ("quiz", "quizzes"),
    ("whiz", "whizzes"),
    ("gas", "gasses"),
    ("nonplus", "nonplusses"),
    ("bus", "buses"),
    ("focus", "focuses"),
    // Irregular verbs and modals; need and dare are ordinary verbs.
    ("be", "is"),
    ("have", "has"),
    ("can", "can"),
    ("will", "will"),
    ("must", "must"),
    ("need", "needs"),
    ("dare", "dares"),
    // Case is kept, including upper-case suffixes.
    ("Live", "Lives"),
    ("LIVE", "LIVES"),
    ("CARRY", "CARRIES"),
    ("BE", "IS"),
    ("Be", "Is"),
    // Capitalised-only dictionary verbs are known in either case.
    ("americanize", "americanizes"),
    ("Americanize", "Americanizes"),
];

const PLURAL: &[(&str, &str)] = &[
    // Case of an irregular plural follows the word; a rule suffix stays lower case.
    ("CHILD", "CHILDREN"),
    ("OX", "OXEN"),
    ("Child", "Children"),
    ("PERSON", "PEOPLE"),
    ("MOUSE", "MICE"),
    ("CRITERION", "CRITERIA"),
    ("BOX", "BOXes"),
    ("ISBN", "ISBNs"),
    ("ID", "IDs"),
    ("alas", "alas"),
    ("territory", "territories"),
    ("box", "boxes"),
    ("bus", "buses"),
    ("status", "statuses"),
    ("quiz", "quizzes"),
    ("hero", "heroes"),
    ("potato", "potatoes"),
    ("photo", "photos"),
    ("wolf", "wolves"),
    ("roof", "roofs"),
    ("chief", "chiefs"),
    ("person", "people"),
    ("mouse", "mice"),
    ("criterion", "criteria"),
    ("analysis", "analyses"),
    ("sheep", "sheep"),
    ("data", "data"),
    ("ISBN", "ISBNs"),
    ("Territory", "Territories"),
    ("policeman", "policemen"),
    ("woman", "women"),
    ("mitosis", "mitoses"),
    // A ch pronounced /k/ takes a plain s; the controls below keep es.
    ("stomach", "stomachs"),
    ("monarch", "monarchs"),
    ("epoch", "epochs"),
    ("loch", "lochs"),
    ("patriarch", "patriarchs"),
    ("eunuch", "eunuchs"),
    ("triptych", "triptychs"),
    ("tech", "techs"),
    ("church", "churches"),
    ("march", "marches"),
    ("larch", "larches"),
    ("couch", "couches"),
    ("beach", "beaches"),
    ("speech", "speeches"),
    // Already plural, so unchanged.
    ("glasses", "glasses"),
    ("men", "men"),
    ("ID", "IDs"),
    ("BOX", "BOXes"),
    ("MOUSE", "MICE"),
    ("Person", "People"),
    ("quiz", "quizzes"),
    ("gas", "gases"),
    ("genus", "genera"),
    ("brother", "brothers"),
    // Plural-only nouns are unchanged, in any case; the real singulars of that
    // shape take es, and a WordNet form still wins.
    ("thanks", "thanks"),
    ("Thanks", "Thanks"),
    ("clothes", "clothes"),
    ("earnings", "earnings"),
    ("geophysics", "geophysics"),
    ("1990s", "1990s"),
    ("measles", "measles"),
    ("avionics", "avionics"),
    ("lens", "lenses"),
    ("summons", "summonses"),
    ("yes", "yeses"),
    ("glans", "glandes"),
    ("cyclops", "cyclopes"),
    // WordNet lists another noun's plural against these lemmas.
    ("diva", "divas"),
    ("sol", "sols"),
    ("Mother-in-Law", "Mothers-in-Law"),
    // Input that is not a word is returned unchanged.
    ("41", "41"),
    ("two words", "two words"),
    // Unknown words ending in s are taken as plural already.
    ("kubernetes", "kubernetes"),
    ("Kubernetes", "Kubernetes"),
    ("moses", "moses"),
    ("facies", "facies"),
    // Unknown words ending in s are taken as plural, with or without the guess.
    ("elaps", "elaps"),
    ("custodes", "custodes"),
    // WordNet lists these only as another part of speech: no rule reduces them.
    ("alas", "alas"),
    // One character is never inflected.
    ("s", "s"),
    ("a", "a"),
    ("I", "I"),
];

// Past tense, American spelling. WordNet's British doubling ("travelled") is
// not produced; the policy chooses the past where WordNet lists several.
const PAST_TENSE: &[(&str, &str)] = &[
    // Hyphenated verbs whose past doubles the final consonant (2026 edition
    // and earlier), and irregular compounds with no WordNet row.
    ("mog", "mogged"),
    ("air-drop", "air-dropped"),
    ("co-occur", "co-occurred"),
    ("cross-refer", "cross-referred"),
    ("screenshot", "screenshotted"),
    ("chit-chat", "chit-chatted"),
    ("reacquaint", "reacquainted"),
    ("by-bid", "by-bid"),
    ("render-set", "render-set"),
    // Compounds of an irregular or doubling verb that WordNet gives no forms.
    ("chicken-fight", "chicken-fought"),
    ("chickenfight", "chickenfought"),
    ("fistfight", "fistfought"),
    ("prizefight", "prizefought"),
    ("film-make", "film-made"),
    ("finedraw", "finedrew"),
    ("sharpshoot", "sharpshot"),
    ("dispread", "dispread"),
    ("re-equip", "re-equipped"),
    // Hyphenated verbs that end in a particle inflect their first element.
    ("log-in", "logged-in"),
    ("matt-up", "matted-up"),
    ("white-out", "whited-out"),
    ("Log-in", "Logged-in"),
    // Regular -ed, -d and consonant + y.
    ("mentor", "mentored"),
    ("live", "lived"),
    ("agree", "agreed"),
    ("carry", "carried"),
    ("play", "played"),
    ("ski", "skied"),
    ("chivy", "chivied"),
    ("honey", "honeyed"),
    ("flambe", "flambeed"),
    ("focus", "focused"),
    ("dream", "dreamed"),
    ("learn", "learned"),
    ("abide", "abided"),
    // Doubling, from WordNet and policy: American -l stays single unless stressed.
    ("stop", "stopped"),
    ("swap", "swapped"),
    ("blog", "blogged"),
    ("vlog", "vlogged"),
    ("photoshop", "photoshopped"),
    ("untag", "untagged"),
    ("cooccur", "cooccurred"),
    ("kidnap", "kidnapped"),
    ("gas", "gassed"),
    ("gel", "gelled"),
    ("compel", "compelled"),
    ("control", "controlled"),
    ("panic", "panicked"),
    ("tarmac", "tarmacked"),
    ("fit", "fitted"),
    ("visit", "visited"),
    ("target", "targeted"),
    ("budget", "budgeted"),
    // American spelling for verbs WordNet doubles.
    ("benefit", "benefited"),
    ("worship", "worshiped"),
    ("combat", "combated"),
    ("travel", "traveled"),
    ("cancel", "canceled"),
    ("label", "labeled"),
    ("model", "modeled"),
    ("signal", "signaled"),
    ("fuel", "fueled"),
    ("dial", "dialed"),
    ("trammel", "trammeled"),
    // Irregular verbs and the policy's choice of sense.
    ("be", "was"),
    ("take", "took"),
    ("go", "went"),
    ("hang", "hung"),
    ("lie", "lay"),
    ("get", "got"),
    ("light", "lit"),
    ("wind", "wound"),
    ("ring", "rang"),
    ("spit", "spat"),
    ("tear", "tore"),
    ("sink", "sank"),
    ("shrink", "shrank"),
    ("fly", "flew"),
    ("slay", "slew"),
    ("strive", "strove"),
    ("shine", "shone"),
    ("undergrow", "undergrew"),
    // Unchanged: zero-change verbs, modals and the defective verb.
    ("cut", "cut"),
    ("bet", "bet"),
    ("quit", "quit"),
    ("wet", "wet"),
    ("bid", "bid"),
    ("can", "can"),
    ("will", "will"),
    ("beware", "beware"),
    // Case is kept; all-caps verbs take upper-case suffixes.
    ("LIVE", "LIVED"),
    ("TAKE", "TOOK"),
    ("Take", "Took"),
    ("Mentor", "Mentored"),
    ("BLOG", "BLOGGED"),
];

// Past participle: the same choices, with the participle slot's own forms.
const PAST_PARTICIPLE: &[(&str, &str)] = &[
    // Hyphenated verbs whose past doubles the final consonant (2026 edition
    // and earlier), and irregular compounds with no WordNet row.
    ("mog", "mogged"),
    ("air-drop", "air-dropped"),
    ("co-occur", "co-occurred"),
    ("cross-refer", "cross-referred"),
    ("screenshot", "screenshotted"),
    ("chit-chat", "chit-chatted"),
    ("reacquaint", "reacquainted"),
    ("by-bid", "by-bid"),
    ("render-set", "render-set"),
    // Compounds of an irregular or doubling verb that WordNet gives no forms.
    ("chicken-fight", "chicken-fought"),
    ("chickenfight", "chickenfought"),
    ("fistfight", "fistfought"),
    ("prizefight", "prizefought"),
    ("film-make", "film-made"),
    ("finedraw", "finedrawn"),
    ("sharpshoot", "sharpshot"),
    ("dispread", "dispread"),
    ("re-equip", "re-equipped"),
    // Hyphenated verbs that end in a particle inflect their first element.
    ("log-in", "logged-in"),
    ("matt-up", "matted-up"),
    ("white-out", "whited-out"),
    // Regular, doubling and American single spellings.
    ("mentor", "mentored"),
    ("prove", "proved"),
    ("abide", "abided"),
    ("blog", "blogged"),
    ("travel", "traveled"),
    ("control", "controlled"),
    // Irregular participles, chosen where WordNet lists several.
    ("take", "taken"),
    ("go", "gone"),
    ("be", "been"),
    ("get", "gotten"),
    ("hang", "hung"),
    ("lie", "lain"),
    ("show", "shown"),
    ("sew", "sewn"),
    ("swell", "swollen"),
    ("wake", "woken"),
    ("strike", "struck"),
    ("ring", "rung"),
    ("sink", "sunk"),
    ("shrink", "shrunk"),
    ("tread", "trodden"),
    ("beget", "begotten"),
    ("forbid", "forbidden"),
    ("bear", "borne"),
    ("beat", "beaten"),
    ("fly", "flown"),
    ("slay", "slain"),
    ("undergrow", "undergrown"),
    // Unchanged: zero-change verbs, modals and the defective verb.
    ("cut", "cut"),
    ("bid", "bid"),
    ("can", "can"),
    ("beware", "beware"),
    // Case is kept.
    ("TAKE", "TAKEN"),
    ("Take", "Taken"),
];

fn check(cases: &[(&str, &str)], f: fn(&str) -> Cow<'_, str>) {
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|&(input, want)| {
            let got = f(input);
            (&*got != want).then(|| format!("{input} -> {got} (want {want})"))
        })
        .collect();
    assert!(wrong.is_empty(), "wrong:\n{}", wrong.join("\n"));
}

#[test]
fn singularize_cases() {
    check(SINGULAR, moult::singularize);
}

#[test]
fn pluralize_cases() {
    check(PLURAL, moult::pluralize);
}

#[test]
fn third_person_singular_cases() {
    check(THIRD_PERSON, moult::third_person_singular);
    let inflector = moult::Inflector::new();
    for &(input, want) in THIRD_PERSON {
        assert_eq!(inflector.third_person_singular(input), want, "{input}");
    }
}

/// Lemmatization: forms that suffix stripping alone gets wrong or that need a
/// part of speech, plus the case-kept results. The expected value is the first
/// candidate with the input's case pattern.
const LEMMA: &[(&str, PartOfSpeech, &str)] = &[
    // Words added in the 2026 edition, and doubled past forms read back.
    ("funner", Adjective, "fun"),
    ("funnest", Adjective, "fun"),
    ("mogged", Verb, "mog"),
    ("air-dropped", Verb, "air-drop"),
    ("co-occurred", Verb, "co-occur"),
    ("fistfought", Verb, "fistfight"),
    ("film-made", Verb, "film-make"),
    ("finedrawn", Verb, "finedraw"),
    ("re-equipped", Verb, "re-equip"),
    ("logged-in", Verb, "log-in"),
    ("logs-in", Verb, "log-in"),
    ("whites-out", Verb, "white-out"),
    // Irregular forms from WordNet's form list.
    ("made", Verb, "make"),
    ("went", Verb, "go"),
    ("was", Verb, "be"),
    ("been", Verb, "be"),
    ("found", Verb, "find"),
    ("saw", Verb, "see"),
    ("going", Verb, "go"),
    // Forms WordNet does not list, added by policy (VERB_EXTRA_FORMS).
    ("alit", Verb, "alight"),
    ("babysat", Verb, "babysit"),
    ("bereft", Verb, "bereave"),
    ("bottlefed", Verb, "bottlefeed"),
    ("breastfed", Verb, "breastfeed"),
    ("cheerled", Verb, "cheerlead"),
    ("custom-made", Verb, "custom-make"),
    ("daydreamt", Verb, "daydream"),
    ("disproven", Verb, "disprove"),
    ("dogfought", Verb, "dogfight"),
    ("flash-froze", Verb, "flash-freeze"),
    ("flash-frozen", Verb, "flash-freeze"),
    ("foreswore", Verb, "foreswear"),
    ("foresworn", Verb, "foreswear"),
    ("greenlit", Verb, "greenlight"),
    ("hand-built", Verb, "hand-build"),
    ("handbuilt", Verb, "handbuild"),
    ("handwritten", Verb, "handwrite"),
    ("handwrote", Verb, "handwrite"),
    ("housebroke", Verb, "housebreak"),
    ("housebroken", Verb, "housebreak"),
    ("housekept", Verb, "housekeep"),
    ("impulse-bought", Verb, "impulse-buy"),
    ("joyridden", Verb, "joyride"),
    ("joyrode", Verb, "joyride"),
    ("misdid", Verb, "misdo"),
    ("misdone", Verb, "misdo"),
    ("misspoke", Verb, "misspeak"),
    ("misspoken", Verb, "misspeak"),
    ("nosedove", Verb, "nosedive"),
    ("overate", Verb, "overeat"),
    // Review round 2: irregular forms of compound verbs WordNet lists without forms.
    ("counterstruck", Verb, "counterstrike"),
    ("sight-sang", Verb, "sight-sing"),
    ("sight-sung", Verb, "sight-sing"),
    ("sightsang", Verb, "sightsing"),
    ("sightsung", Verb, "sightsing"),
    ("stock-taken", Verb, "stock-take"),
    ("stock-took", Verb, "stock-take"),
    ("unsaw", Verb, "unsee"),
    ("unseen", Verb, "unsee"),
    ("overeaten", Verb, "overeat"),
    ("overfed", Verb, "overfeed"),
    ("overleapt", Verb, "overleap"),
    ("overthought", Verb, "overthink"),
    ("regrew", Verb, "regrow"),
    ("regrown", Verb, "regrow"),
    ("reshot", Verb, "reshoot"),
    ("resold", Verb, "resell"),
    ("shorn", Verb, "shear"),
    ("spoonfed", Verb, "spoonfeed"),
    ("stricken", Verb, "strike"),
    ("sunburnt", Verb, "sunburn"),
    ("tailor-made", Verb, "tailor-make"),
    ("trouble-shot", Verb, "trouble-shoot"),
    ("troubleshot", Verb, "troubleshoot"),
    ("undergrown", Verb, "undergrow"),
    ("underran", Verb, "underrun"),
    ("underspent", Verb, "underspend"),
    ("unladen", Verb, "unlade"),
    ("unwove", Verb, "unweave"),
    ("unwoven", Verb, "unweave"),
    // ... but a base verb of the same spelling stays first (LEMMA_CHOICE).
    ("bode", Verb, "bode"),
    ("rebound", Verb, "rebound"),
    // Regular forms through the checked rules, including doubling and -ied.
    ("running", Verb, "run"),
    ("stopped", Verb, "stop"),
    ("babysitting", Verb, "babysit"),
    ("autopsied", Verb, "autopsy"),
    ("hating", Verb, "hate"),
    // A form with two readings: the curated base verb wins.
    ("lay", Verb, "lay"),
    // The part of speech decides.
    ("better", Adjective, "good"),
    ("better", Adverb, "well"),
    ("later", Adjective, "late"),
    ("modest", Adjective, "modest"),
    // Case is kept.
    ("Made", Verb, "Make"),
    ("MADE", Verb, "MAKE"),
    ("Went", Verb, "Go"),
    // Unknown words are unchanged.
    ("qwzzxed", Verb, "qwzzxed"),
    ("qwzzx", Adjective, "qwzzx"),
    // The noun reading is singularize.
    ("leaves", Noun, "leaf"),
    ("mice", Noun, "mouse"),
];

#[test]
fn lemma_cases() {
    let wrong: Vec<String> = LEMMA
        .iter()
        .filter_map(|&(input, pos, want)| {
            let got = moult::lemmatize(input, pos);
            (&*got != want).then(|| format!("{input} ({pos:?}) -> {got} (want {want})"))
        })
        .collect();
    assert!(wrong.is_empty(), "wrong:\n{}", wrong.join("\n"));
    for &(input, pos, _) in LEMMA.iter().filter(|r| r.1 == Noun) {
        assert_eq!(moult::lemmatize(input, pos), moult::singularize(input));
    }
}

#[test]
fn past_tense_cases() {
    check(PAST_TENSE, moult::past_tense);
}

#[test]
fn past_participle_cases() {
    check(PAST_PARTICIPLE, moult::past_participle);
}

#[test]
fn doubled_past_forms_hold_no_non_word() {
    for (word, want) in [
        ("mog", "mogged"),
        ("air-drop", "air-dropped"),
        ("co-occur", "co-occurred"),
        ("cross-refer", "cross-referred"),
        ("by-bid", "by-bid"),
        ("render-set", "render-set"),
        ("fistfight", "fistfought"),
        ("film-make", "film-made"),
        ("sharpshoot", "sharpshot"),
        ("dispread", "dispread"),
        ("re-equip", "re-equipped"),
        ("log-in", "logged-in"),
        ("matt-up", "matted-up"),
        ("white-out", "whited-out"),
    ] {
        let tense: Vec<_> = moult::past_tense_forms(word).collect();
        let participle: Vec<_> = moult::past_participle_forms(word).collect();
        assert_eq!(tense.first().map(|f| &**f), Some(want), "{word}: {tense:?}");
        assert_eq!(
            participle.first().map(|f| &**f),
            Some(want),
            "{word}: {participle:?}"
        );
        for f in tense.iter().chain(&participle) {
            assert!(
                moult::verb_readings(f).any(|r| r.lemma == word),
                "{word}: {f} does not read back"
            );
        }
    }
}
