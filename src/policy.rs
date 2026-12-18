//! Curated policy lists. These are hand-written decisions, licensed
//! Apache-2.0 like the rest of the code; they are not WordNet data and the
//! data generator never copies them into the generated tables. The runtime
//! consults them before the generated tables.
//!
//! Every list is sorted by its first element in byte order, and every entry
//! carries a comment giving its reason. The generator checks that each entry
//! still matches a live ambiguity or a real WordNet form and refuses to write
//! tables while any ambiguity is unclassified.
//!
//! Guiding rule: the output must be safe to show a user. Prefer the reading
//! an ordinary modern text means; where no reading is clearly right, leave
//! the word unchanged rather than invent an obscure or wrong one.

use crate::pos::PartOfSpeech;
use crate::verb_form::VerbForms;

/// Nouns returned unchanged in both directions: zero plurals ("sheep") and
/// nouns whose `-s` form should not be stripped ("news", "data"). Each must
/// be a lower-case WordNet noun. A word belongs here only when its `-s` form is
/// misleading; "glasses" and "metrics" are deliberately absent, because their
/// singulars are the ordinary words.
pub(crate) static INVARIANT: &[&str] = &[
    // Sorted by byte order. Groups: zero plurals; singulars in -s and
    // plural-only nouns; fields of study in -ics (not classics, graphics,
    // harmonics, mnemonics, polemics, quadratics, statistics, tactics or
    // metrics, whose singulars are common countable nouns); mass nouns.
    "acoustics",       // field of study
    "acrobatics",      // activity
    "advice",          // mass noun
    "aerodynamics",    // field of study
    "aesthetics",      // field of study
    "aircraft",        // zero plural
    "ammunition",      // mass noun
    "athletics",       // field of study and sport
    "baggage",         // mass noun
    "bedding",         // mass noun
    "bellows",         // singular and plural; bellow is a verb
    "bison",           // zero plural
    "calisthenics",    // activity
    "carp",            // zero plural for the fish
    "cattle",          // plural-only herd noun
    "ceramics",        // craft or field
    "chassis",         // singular and plural
    "civics",          // field of study
    "clergy",          // collective; clergies is wrong
    "clothing",        // mass noun
    "cod",             // zero plural for the fish
    "corps",           // singular and plural; corp is not the word
    "crossroads",      // singular and plural; crossroad is rare
    "cybernetics",     // field of study
    "data",            // mass noun; datum is rare
    "deer",            // zero plural
    "dermatoglyphics", // field of study; the singular is not the word
    "dialectics",      // field of study
    "dynamics",        // field of study; also group dynamics
    "economics",       // field of study
    "electronics",     // field of study
    "equipment",       // mass noun
    "ergonomics",      // field of study
    "esthetics",       // field of study
    "ethics",          // field of study
    "evidence",        // mass noun
    "eyeglasses",      // plural-only; eyeglass is a lens
    "feedback",        // mass noun
    "firmware",        // mass noun
    "fish",            // zero plural in ordinary use; WordNet's fishes is the rare species sense
    "forensics",       // field of study
    "furniture",       // mass noun
    "gallows",         // singular and plural
    "genetics",        // field of study
    "gentry",          // collective; gentries is wrong
    "grouse",          // zero plural for the bird
    "gymnastics",      // sport
    "hardware",        // mass noun
    "headquarters",    // singular and plural
    "heroics",         // plural-only; heroic is an adjective
    "homework",        // mass noun
    "hovercraft",      // zero plural
    "hydraulics",      // field of study
    "hysterics",       // plural-only; hysteric is a person
    "informatics",     // field of study
    "information",     // mass noun
    "innings",         // singular and plural
    "isometrics",      // activity
    "jeans",           // plural-only garment; jean is cloth
    "jewellery",       // mass noun, British spelling
    "jewelry",         // mass noun
    "knowledge",       // mass noun
    "kudos",           // singular mass noun
    "linguistics",     // field of study
    "livestock",       // mass noun
    "logistics",       // field of study
    "luggage",         // mass noun
    "machinery",       // mass noun
    "mathematics",     // field of study
    "means",           // singular and plural; mean is a different word
    "mechanics",       // field of study
    "metadata",        // mass noun, like data
    "mews",            // singular and plural; mew is a bird or a cry
    "moose",           // zero plural
    "news",            // singular mass noun
    "offspring",       // zero plural
    "optics",          // field of study
    "pants",           // plural-only garment; pant is a gasp
    "paperwork",       // mass noun
    "personnel",       // mass noun
    "pharmaceutics",   // field of study
    "phonetics",       // field of study
    "physics",         // field of study; physic is a medicine
    "pliers",          // plural-only tool; plier is not the word
    "police",          // plural collective; policy: never singularized
    "politics",        // field of study
    "poultry",         // mass noun
    "pragmatics",      // field of study
    "propaedeutics",   // field of study
    "pyrotechnics",    // field of study and display
    "research",        // mass noun
    "riches",          // plural-only; rich is an adjective
    "robotics",        // field of study
    "rubbish",         // mass noun
    "salmon",          // zero plural
    "scenery",         // mass noun
    "semantics",       // field of study
    "series",          // singular and plural
    "shambles",        // singular; shamble is a verb
    "shears",          // plural-only tool; shear is a verb
    "sheep",           // zero plural
    "shorts",          // plural-only garment; short is a film or an adjective
    "software",        // mass noun
    "spacecraft",      // zero plural
    "species",         // singular and plural; specie means coin
    "statics",         // field of study
    "sunglasses",      // plural-only; sunglass is not the word
    "swine",           // zero plural
    "therapeutics",    // field of study
    "thermodynamics",  // field of study
    "thrips",          // singular and plural for the insect
    "trousers",        // plural-only garment; trouser is rare
    "trout",           // zero plural
    "underwear",       // mass noun
    "vermin",          // collective
    "watercraft",      // zero plural
    "whereabouts",     // plural-only; whereabout is not the word
    "wildlife",        // mass noun
];

/// `(singular, plural)` pairs that WordNet's form list lacks. The singular
/// must be a lower-case WordNet noun with no form at all in the list, so both
/// directions need the entry. WordNet already lists most canonical irregulars
/// (man, child, tooth, foot, goose, mouse, ox, criterion, datum, index,
/// wolf, knife, ...) and the compounds of child, foot, goose, louse, mouse,
/// tooth and wife; they need no entry. Where WordNet lists a form but the
/// modern plural differs, use [`PLURAL_CHOICE`].
pub(crate) static IRREGULAR: &[(&str, &str)] = &[
    // Sorted by byte order. Pairs WordNet's form list lacks entirely: the lemma
    // has no form at all, so neither direction can come from the tables.
    ("alga", "algae"),                 // Latin plural
    ("bacterium", "bacteria"),         // Latin plural
    ("person", "people"),              // WordNet has no form for it
    ("schoolchild", "schoolchildren"), // compound of child; WordNet lists the other -child compounds
];

/// `(input, output)` choices for a singularize input with more than one
/// reading: two lemmas share the plural ("cookies"), a form maps to several
/// lemmas ("leaves"), or an irregular form is a noun itself ("men"). An
/// output equal to the input means "keep unchanged".
pub(crate) static SINGULAR_CHOICE: &[(&str, &str)] = &[
    // Sorted by byte order. Each comment starts with its class: B1 (two
    // lemmas share one regular plural), B2 (one form maps to several
    // lemmas), C (an irregular form that is itself a noun).
    ("adzes", "adze"),                        // B1: adz is the variant spelling
    ("aeries", "aerie"),                      // B1: aery is the variant spelling
    ("annexes", "annex"),                     // B1: annexe is the British variant
    ("anomies", "anomie"),                    // B1: anomy is the variant spelling
    ("apses", "apse"), // B1: apsis is the astronomical term; apse is the architectural word
    ("asbestoses", "asbestosis"), // B1: asbestos is a mass noun with no plural
    ("assegais", "assegai"), // B2: assagai is the variant spelling
    ("aunties", "auntie"), // B1: auntie is the commoner spelling
    ("auspices", "auspices"), // B2: keep: used as a plural-only noun (under the auspices of); the singular is rare
    ("axes", "axis"),         // B2: axis is the common noun; ax or axe are the tool
    ("bacchantes", "bacchante"), // B2: bacchante is the female votary, the plural form in use
    ("bases", "base"), // B2: base is the common noun; basis takes its own bases only in the formal reading
    ("battle-axes", "battle-axe"), // B1: battle-ax is the US variant
    ("beadsmen", "beadsman"), // B2: bedesman is the variant spelling
    ("beanies", "beanie"), // B1: beany is the adjective
    ("bennies", "bennie"), // B1: benny is the variant spelling
    ("bizes", "biz"),  // B1: bize is not a word
    ("blintzes", "blintz"), // B1: blintze is the variant spelling
    ("bogies", "bogie"), // B1: bogy is the variant spelling
    ("bolshies", "bolshie"), // B1: bolshy is the adjective
    ("booties", "bootie"), // B1: booty means plunder; the footwear reading is the plural in use
    ("breakaxes", "breakaxe"), // B1: breakax is the US variant
    ("brethren", "brother"), // C: archaic plural of brother; reduce
    ("broadaxes", "broadaxe"), // B1: broadax is the US variant
    ("burnouses", "burnous"), // B1: burnouse is the variant spelling
    ("caddies", "caddie"), // B1: the golf reading; caddy is the tea box
    ("candelabra", "candelabra"), // C: keep: widely used as a singular; candelabrum is rare
    ("capitula", "capitulum"), // C: Latin plural; reduce
    ("cartouches", "cartouche"), // B1: cartouch is the variant spelling
    ("catties", "catty"), // B1: catty is the unit of weight
    ("caves", "cave"), // B1: cafe is a stem artefact
    ("chasses", "chasses"), // B1: keep: chasse (a liqueur chaser) and chassis (which is its own plural) both read; leave it unchanged
    ("chevaux-de-frise", "chevaux-de-frise"), // C: keep: singular and plural, and rare
    ("cineraria", "cineraria"), // C: keep: the plant's own name, used as a singular
    ("clostridia", "clostridium"), // C: Latin plural; reduce
    ("cocci", "coccus"),    // C: Latin plural; reduce
    ("cohoes", "coho"),     // B1: cohoe is the variant spelling
    ("cola", "cola"),       // C: keep: the drink dominates; colon takes colons
    ("cookies", "cookie"),  // B1: the biscuit and web reading; cooky is the variant
    ("coolies", "coolie"),  // B1: cooly is the variant spelling
    ("corpses", "corpse"),  // B1: corps is singular and plural
    ("corrigenda", "corrigendum"), // C: Latin plural; reduce
    ("cowries", "cowrie"),  // B1: cowry is the variant spelling
    ("crosses", "cross"),   // B1: crosse is the lacrosse stick
    ("cruses", "cruse"),    // B1: crus is the shin
    ("darkies", "darkie"),  // B1: variant spelling of an offensive word; either way the same word
    ("dearies", "dearie"),  // B1: deary is the variant spelling
    ("dickies", "dickie"),  // B1: dicky is the variant spelling
    ("dive", "dive"),       // C: keep: dive is the common noun; diva takes divas
    ("djinn", "djinn"),     // B2: keep: djinn is both the plural and the common singular
    ("doggies", "doggie"),  // B1: doggy is the variant spelling
    ("dogies", "dogie"),    // B1: dogy is the variant spelling
    ("dominoes", "domino"), // C: regular -oes plural; reduce
    ("eclipses", "eclipse"), // B1: eclipsis is a rare grammatical term
    ("ellipses", "ellipses"), // B1: keep: the shapes and the punctuation marks are both common; leave it unchanged
    ("elves", "elf"),         // C: irregular plural; reduce
    ("entozoa", "entozoon"),  // B2: entozoan is the variant
    ("ephemera", "ephemera"), // C: keep: used as a mass or plural noun; ephemeron is rare
    ("epicardia", "epicardium"), // C: Latin plural; reduce
    ("epizoa", "epizoon"),    // B2: epizoan is the variant
    ("eyries", "eyrie"),      // B1: eyry is the variant spelling
    ("faeries", "faerie"),    // B1: faery is the variant spelling
    ("fesses", "fess"),       // B1: fesse is the variant spelling
    ("fives", "five"),        // B1: fife is the flute
    ("floozies", "floozie"),  // B1: floozy is the variant spelling
    ("galactoses", "galactose"), // B1: galactosis is a rare medical term
    ("gendarmeries", "gendarmerie"), // B1: gendarmery is the variant spelling
    ("goonies", "goonie"),    // B1: goony is the variant spelling
    ("graffiti", "graffiti"), // C: keep: used as a mass noun; graffito is rare
    ("grannies", "granny"),   // B1: granny is the commoner spelling
    ("grotesqueries", "grotesquerie"), // B1: grotesquery is the variant spelling
    ("halteres", "haltere"),  // B2: halter takes halters
    ("hankies", "hankie"),    // B1: hanky is the variant spelling
    ("hippies", "hippie"),    // B1: hippy is the variant spelling
    ("hoagies", "hoagie"),    // B1: hoagy is the variant spelling
    ("honkies", "honkie"),    // B1: honky is the variant spelling
    ("hypochondria", "hypochondria"), // C: keep: the condition; hypochondrium is anatomical
    ("junkies", "junkie"),    // B1: junky is the variant spelling
    ("kelpies", "kelpie"),    // B1: kelpy is the adjective
    ("ketoses", "ketose"),    // B1: ketosis is a mass condition
    ("kiddies", "kiddie"),    // B1: kiddy is the variant spelling
    ("knobkerries", "knobkerrie"), // B1: knobkerry is the variant spelling
    ("largesses", "largesse"), // B1: largess is the US variant
    ("leaves", "leaf"),       // B2: the noun reading; leave takes leaves only as a rare noun
    ("lei", "lei"),           // C: keep: the garland; leu takes leus or lei only for the coin
    ("lenses", "lens"),       // B1: lense is not a word
    ("litai", "litas"),       // B2: lit is the old coin
    ("loonies", "loonie"),    // B1: loony is the variant spelling
    ("marquises", "marquis"), // B1: marquise is the feminine title; marquises is the usual plural of marquis
    ("masses", "mass"),       // B1: masse is a billiards shot
    ("meanies", "meanie"),    // B1: meany is the variant spelling
    ("memoranda", "memorandum"), // C: Latin plural; reduce
    ("men", "man"),           // C: irregular plural; reduce
    ("misses", "miss"),       // B1: missis is the dialect form of missus
    ("mollies", "molly"),     // B1: mollie is the variant spelling
    ("monades", "monad"),     // B2: monas is the genus
    ("motives", "motive"),    // B1: motif has its own plural motifs
    ("mycobacteria", "mycobacterium"), // C: Latin plural; reduce
    ("nookies", "nookie"),    // B1: nooky is the variant spelling
    ("oedemata", "oedema"),   // B2: keep the input's British spelling
    ("oesophagi", "oesophagus"), // B2: keep the input's British spelling
    ("oraches", "orache"),    // B1: orach is the variant spelling
    ("organdies", "organdie"), // B1: organdy is the variant spelling
    ("oxen", "ox"),           // C: irregular plural; reduce
    ("panties", "panty"),     // B1: pantie is the variant spelling
    ("paraleipses", "paraleipsis"), // B2: keep the input's spelling
    ("paramecia", "paramecium"), // C: Latin plural; reduce
    ("paraphrases", "paraphrase"), // B1: paraphrasis is a rare form
    ("pavises", "pavise"),    // B1: pavis is the variant spelling
    ("pickaxes", "pickaxe"),  // B1: pickax is the US variant
    ("pinches", "pinch"),     // B1: pinche is not a word
    ("pinkies", "pinkie"),    // B1: pinky is the variant spelling
    ("pixies", "pixie"),      // B1: pixy is the variant spelling
    ("plectra", "plectrum"),  // B2: plectron is the variant
    ("ploughmen", "ploughman"), // B2: keep the input's British spelling
    ("poleaxes", "poleaxe"),  // B1: poleax is the US variant
    ("pooves", "pooves"), // B1: keep: both candidates are slurs or obscure, so leave it unchanged
    ("prothalamia", "prothalamion"), // B2: prothalamion is the title word
    ("pubes", "pubes"),   // C: keep: the region; pubis is anatomical
    ("punkies", "punkie"), // B1: punky is the adjective
    ("quickies", "quickie"), // B1: quicky is the variant spelling
    ("reeves", "reeve"),  // B1: reef takes reefs
    ("reveries", "reverie"), // B1: revery is the variant spelling
    ("reverses", "reverse"), // B1: revers is the lapel
    ("roomies", "roomie"), // B1: roomy is the adjective
    ("saves", "save"),    // B1: safe takes safes
    ("scholia", "scholium"), // C: Latin plural; reduce
    ("senses", "sense"),  // B1: sens is a coin
    ("serves", "serve"),  // B1: serf takes serfs
    ("sharpies", "sharpie"), // B1: sharpy is the variant spelling
    ("shittim", "shittim"), // C: keep: the wood; shittah is rare
    ("shofroth", "shofar"), // B2: shofar is the standard spelling
    ("signore", "signore"), // C: keep: the Italian title; signora takes signore only in Italian
    ("signori", "signore"), // B2: signore is the modern Italian title
    ("sises", "sis"),     // B1: sise is a variant of size
    ("smoothies", "smoothie"), // B1: smoothy is the variant spelling
    ("softies", "softie"), // B1: softy is the variant spelling
    ("soles", "sole"),    // B2: sol is the coin or the colloid
    ("spirilla", "spirillum"), // C: Latin plural; reduce
    ("stamina", "stamina"), // C: keep: the endurance noun dominates; stamen takes stamens
    ("staphylococci", "staphylococcus"), // C: Latin plural; reduce
    ("stigmata", "stigma"), // C: Latin plural; reduce
    ("stogies", "stogie"), // B1: stogy is the variant spelling
    ("streptococci", "streptococcus"), // C: Latin plural; reduce
    ("stymies", "stymie"), // B1: stymy is the variant spelling
    ("synapses", "synapse"), // B1: synapsis is the rare cell-biology term
    ("taeniae", "taenia"), // B2: keep the input's Latin spelling
    ("taxes", "tax"),     // B2: taxis takes taxes only in biology
    ("teeth", "tooth"),   // C: irregular plural; reduce
    ("townies", "townie"), // B1: towny is the variant spelling
    ("trivia", "trivia"), // C: keep: the mass noun dominates; trivium is rare
    ("vases", "vase"),    // B1: vas is the anatomical duct
    ("weirdies", "weirdie"), // B1: weirdy is the variant spelling
];

/// `(lemma, plural)` choices for the plural of a lemma WordNet lists a form
/// for. Either the plural is ambiguous (two or more WordNet forms, self-forms
/// included, or only the doubled-consonant "busses"), or the modern plural
/// differs from the rare, archaic or formal one WordNet lists. The plural is
/// one of the lemma's WordNet forms or its regular rule plural.
pub(crate) static PLURAL_CHOICE: &[(&str, &str)] = &[
    // Sorted by byte order. Two kinds: a lemma with two or more WordNet forms
    // (class D), and a deliberate preference for the modern regular plural over
    // the rare, archaic or mistaken form WordNet lists.
    ("anus", "anuses"), // regular plural; WordNet lists only anus itself
    ("auditorium", "auditoriums"), // auditoria is formal
    ("aura", "auras"),  // aurae is rare
    ("ban", "bans"),    // WordNet's bani is the Romanian coin
    ("bandit", "bandits"), // banditti is archaic
    ("brother", "brothers"), // WordNet lists only brethren, which stays a singular input
    ("bus", "buses"),   // standard plural; busses is the variant
    ("callus", "calluses"), // calli is rare
    ("camera", "cameras"), // camerae is the legal chamber sense
    ("caryopsis", "caryopses"), // standard botanical plural
    ("chapati", "chapatis"), // chapaties is not used
    ("chapatti", "chapattis"), // chapatties is not used
    ("cherub", "cherubs"), // cherubim is the Hebrew plural
    ("chlamys", "chlamyses"), // regular plural; chlamydes is the Greek plural
    ("colon", "colons"), // anatomy and punctuation; colones and cola are not it
    ("coma", "comas"),  // comae is the astronomical sense
    ("consortium", "consortiums"), // consortia is formal
    ("cylix", "cylices"), // standard classical plural
    ("diva", "divas"),  // WordNet's dive is the Italian plural, and a common noun
    ("dogma", "dogmas"), // dogmata is rare
    ("duo", "duos"),    // WordNet's dui is not English
    ("duodenum", "duodena"), // standard medical plural; duodenums is also correct
    ("edema", "edemas"), // regular plural; edemata is formal
    ("esophagus", "esophagi"), // standard medical plural; esophaguses is also correct
    ("fellah", "fellahin"), // standard plural; fellaheen is a variant
    ("fez", "fezzes"),  // standard plural; fezes is wrong
    ("formula", "formulas"), // formulae is formal
    ("forum", "forums"), // fora is formal
    ("gas", "gases"),   // standard plural; gasses is the variant and gas is the singular
    ("genius", "geniuses"), // genii is the spirit sense
    ("genus", "genera"), // standard plural; genuses is rare and genus is the singular
    ("gymnasium", "gymnasiums"), // gymnasia is formal
    ("gynoecium", "gynoecia"), // standard botanical plural
    ("hallah", "hallahs"), // regular plural; hallot is Hebrew
    ("halter", "halters"), // WordNet's halteres is the insect organ
    ("hippopotamus", "hippopotamuses"), // hippopotami is rare
    ("hydra", "hydras"), // hydrae is rare
    ("hymenium", "hymenia"), // standard biological plural
    ("ichthyosaurus", "ichthyosauruses"), // regular plural; ichthyosauri is formal
    ("imago", "imagos"), // regular plural; imagoes and imagines are the others
    ("iris", "irises"), // irides is anatomical
    ("krone", "kroner"), // the Danish and Norwegian plural; kronen is the German
    ("lat", "lats"),    // regular plural; lati is Latvian
    ("litas", "litai"), // the Lithuanian plural; litu is the genitive
    ("loggia", "loggias"), // WordNet's loggie is not English
    ("lustre", "lustres"), // lustra is a five-year period
    ("man-of-war", "men-of-war"), // the compound plural; men-o'-war is a variant
    ("mausoleum", "mausoleums"), // mausolea is formal
    ("monad", "monads"), // WordNet's monades is the Greek plural
    ("muskellunge", "muskellunges"), // WordNet lists a variant spelling as the plural
    ("novella", "novellas"), // WordNet's novelle is Italian
    ("octopus", "octopuses"), // octopi is a mistaken Latin plural
    ("os", "oses"),     // the regular plural; ossa is bone, osar is esker, and ora is mouth
    ("pea", "peas"),    // WordNet's pease is archaic
    ("penis", "penises"), // penes is anatomical
    ("persona", "personas"), // personae is formal
    ("planetarium", "planetariums"), // planetaria is formal
    ("podium", "podiums"), // podia is formal
    ("quiz", "quizzes"), // standard plural; quizes is wrong
    ("real", "reals"),  // regular plural; reales is Spanish
    ("rotl", "rotls"),  // regular plural
    ("sanitarium", "sanitariums"), // sanitaria is formal
    ("schema", "schemas"), // schemata is formal
    ("seraph", "seraphs"), // seraphim is the Hebrew plural
    ("shophar", "shophars"), // regular plural; shophroth is Hebrew
    ("sol", "sols"),    // WordNet's soles is the plural of sole
    ("solarium", "solariums"), // solaria is formal
    ("solo", "solos"),  // soli is musical jargon
    ("soprano", "sopranos"), // soprani is musical jargon
    ("sphinx", "sphinxes"), // sphinges is rare
    ("stadium", "stadiums"), // stadia is formal
    ("starets", "startsy"), // the Russian plural in English use; staretses is not
    ("stigma", "stigmas"), // stigmata stays a singular input
    ("substratum", "substrata"), // standard plural; substratums is rare
    ("swami", "swamis"), // swamies is not used
    ("symposium", "symposiums"), // symposia is formal
    ("tallith", "talliths"), // regular plural; the others are Hebrew
    ("taxi", "taxis"),  // taxies is rare
    ("tenia", "teniae"), // standard medical plural
    ("terrarium", "terrariums"), // terraria is formal
    ("thesaurus", "thesauruses"), // thesauri is formal
    ("torso", "torsos"), // torsi is rare
    ("trauma", "traumas"), // traumata is rare
    ("tuba", "tubas"),  // tubae is rare
    ("turf", "turfs"),  // WordNet's turves is archaic
    ("ultimatum", "ultimatums"), // ultimata is formal
    ("vacuum", "vacuums"), // vacua is formal
    ("vagina", "vaginas"), // vaginae is rare
    ("vertigo", "vertigoes"), // standard plural; vertigines is formal
    ("yeshiva", "yeshivas"), // regular plural; yeshivot is Hebrew
    ("yogi", "yogis"),  // WordNet's yogin is the other singular
    ("zero", "zeros"),  // zeroes is the rarer spelling
];

/// `(lemma, form)` WordNet form pairs dropped entirely: typos, misattached
/// variants, and forms that are not plurals ("cry", "crying").
pub(crate) static EXCLUDED_FORMS: &[(&str, &str)] = &[
    // Sorted by byte order. Groups: typos and misattached variant plurals;
    // forms that are not plurals.
    ("antheridium", "andtheridia"),     // typo for antheridia
    ("argali", "araglis"),              // typo for argalis
    ("bicentenary", "bicennaries"),     // typo for bicentenaries
    ("bicentennial", "bicennaries"),    // typo for bicentennials
    ("brent", "brants"),                // form of the variant brant
    ("cercaria", "cercariiae"),         // typo for cercariae
    ("cry", "crying"),                  // the gerund, not a plural
    ("cry", "cryings"),                 // the gerund, not a plural
    ("diaeresis", "diaerses"),          // typo for diaereses
    ("diathesis", "diathses"),          // typo for diatheses
    ("filaria", "filariiae"),           // typo for filariae
    ("gemsbok", "gemboks"),             // typo for gemsboks
    ("gemsbuck", "gembucks"),           // typo for gemsbucks
    ("glochidium", "glochidcia"),       // typo for glochidia
    ("ichthyosaur", "ichthyosauruses"), // the plural of ichthyosaurus, misattached
    ("madrono", "madornos"),            // typo for madronos
    ("rachis", "rhachises"),            // plural of the variant spelling rhachis, misattached
    ("rebato", "rabatos"),              // plural of the variant rabato, misattached
    ("sahuaro", "saguaros"),            // plural of the variant saguaro, misattached
    ("sente", "listente"),              // typo for lisente
    ("stotinka", "stotkini"),           // typo for stotinki
    ("thyrse", "therses"),              // typo for thyrses
    ("tiro", "tyros"),                  // plural of the variant tyro, misattached
    ("turaco", "touracos"),             // plural of the variant touraco, misattached
];

/// Known nouns ending in "ch" whose plural is plain `-s` because the "ch" is
/// not the sound in "church" (stomachs, not stomaches). Every other noun
/// ending in "ch" (church, march, couch, speech, ...) takes `-es`. Each must be a
/// lower-case WordNet noun ending in "ch" that no WordNet form or other list
/// already settles.
pub(crate) static CH_REGULAR: &[&str] = &[
    // Sorted by byte order.
    "amphibrach",    // metrical foot; Greek, ch is /k/
    "azedarach",     // the chinaberry tree; /k/
    "azederach",     // variant of azedarach
    "conch", // marine snail; -chs and -ches are both standard, -chs is the dictionaries' first
    "coronach", // Gaelic dirge; /k/ or /x/
    "cromlech", // Welsh stone circle; /k/ or /x/
    "dibrach", // metrical foot; Greek, /k/
    "diptych", // two-panel artwork; /k/
    "distich", // couplet; /k/
    "elasmobranch", // shark or ray; -branch is Greek branchia, /k/
    "eparch", // Orthodox bishop; /k/
    "epoch", // era; /k/
    "ethnarch", // ruler of a people; /k/
    "eunuch", // castrated man; /k/
    "exarch", // Byzantine viceroy; /k/
    "hierarch", // high priest; /k/
    "isotach", // line of equal wind speed; /k/
    "lamellibranch", // bivalve mollusc; /k/
    "loch",  // Scottish lake; /x/ or /k/
    "logomach", // one who fights over words; /k/
    "matriarch", // female head of a family; /k/
    "moloch", // the thorny lizard; /k/
    "monarch", // sovereign; /k/
    "nebbech", // Yiddish nebbish; /x/
    "nudibranch", // sea slug; /k/
    "oligarch", // member of a ruling few; /k/
    "patriarch", // male head of a family; /k/
    "pibroch", // Highland bagpipe music; /x/ or /k/
    "rugelach", // pastry; /x/, so -s is the English plural
    "ruggelach", // variant of rugelach
    "sandarach", // resin or its tree; /k/
    "stomach", // organ; /k/
    "sumach", // variant of sumac; /k/
    "symposiarch", // master of a banquet; /k/
    "tach",  // tachometer; /k/
    "taoiseach", // Irish prime minister; /x/
    "tech",  // technician or technology; /k/
    "triptych", // three-panel artwork; /k/
];

/// Known nouns that end in `s` after a consonant or `e` (the shape of a plural)
/// but are real singulars, so pluralize adds `-es` instead of leaving them as
/// the plural they look like. Nearly every other WordNet noun of that shape with
/// no listed plural (thanks, clothes, earnings, 1990s) is already plural. Each
/// must be a lower-case WordNet noun of that shape that no WordNet form or
/// other list already settles.
pub(crate) static S_REGULAR: &[&str] = &[
    // Sorted by byte order.
    "lens",    // optical element; the singular of lenses
    "summons", // court order; the plural is summonses
    "yes",     // an affirmative vote or answer; the plural is yeses
];

/// Known nouns ending in "man" whose plural is `-mans`, not `-men`, because
/// "man" is not the word man. Every other noun ending in "man" (policeman,
/// fireman, woman, ...) takes `-men`. Each must be a lower-case WordNet noun
/// ending in "man".
pub(crate) static MAN_REGULAR: &[&str] = &[
    // Sorted by byte order.
    "brahman",       // Hindu priest or the absolute; a Sanskrit word
    "caiman",        // reptile; Spanish
    "cayman",        // reptile; Spanish
    "ceriman",       // the monstera plant
    "cousin-german", // first cousin; german is "of the same parents"
    "dolman",        // Turkish robe or hussar jacket
    "dragoman",      // interpreter; Arabic
    "hanuman",       // the langur monkey, from the Hindu god
    "hooman",        // informal spelling of human
    "human",         // etymologically unrelated to man
    "life-of-man",   // a plant name
    "liman",         // Turkish estuary or lagoon
    "ottoman",       // sofa, fabric or Turk; Turkish
    "roman",         // the upright typeface
    "saman",         // the rain tree
    "shaman",        // Tungus priest
    "soman",         // the nerve agent
    "talisman",      // charm; Arabic
    "zaman",         // the rain tree
];

/// `(form, part of speech, lemma)`: the lemma that comes first among the
/// candidates of `form` as that part of speech. A row settles an ambiguity the
/// generator reports as L1 (a listed form, or the word itself, competing with
/// another reading) and may also settle an L2 one (rules only). Sorted by
/// `(form, part of speech)`; the part of speech is never `Noun`, whose
/// answers come from the noun lists above. The lemma is one of the form's
/// candidates. Each entry's comment starts with its class tag.
pub(crate) static LEMMA_CHOICE: &[(&str, PartOfSpeech, &str)] = &[
    // Sorted by byte order of the form, then part of speech (verb, adjective,
    // adverb). Groups: past tenses and participles of irregular verbs; spelling
    // variants; comparatives and superlatives; words the rules misread.
    ("abye", PartOfSpeech::Verb, "abye"), // L1: spelling variant of aby; a lemma stays itself
    ("after", PartOfSpeech::Adjective, "after"), // L1: lemma in its own right (the after part); not a comparative of aft
    ("appalled", PartOfSpeech::Verb, "appall"),  // L1: US and common spelling; appal is the variant
    ("appalling", PartOfSpeech::Verb, "appall"), // L1: US and common spelling; appal is the variant
    ("best", PartOfSpeech::Adjective, "good"), // L1: superlative of good; the adjective best (best of all) second
    ("best", PartOfSpeech::Adverb, "well"), // L1: superlative of well; best as its own adverb second
    ("better", PartOfSpeech::Adjective, "good"), // L1: comparative of good; well (in good health) and better itself after
    ("better", PartOfSpeech::Adverb, "well"),    // L1: comparative of well
    ("bigger", PartOfSpeech::Adjective, "big"),  // L1: comparative of big
    ("bittier", PartOfSpeech::Adjective, "bitty"), // L1: bitty is the usual spelling; bittie variant
    ("bittiest", PartOfSpeech::Adjective, "bitty"), // L1: bitty is the usual spelling; bittie variant
    ("bode", PartOfSpeech::Verb, "bode"), // L1: base verb bode (portend) outweighs bode as archaic past of bide
    ("bonnier", PartOfSpeech::Adjective, "bonny"), // L1: bonny is the usual spelling; bonnie variant
    ("bonniest", PartOfSpeech::Adjective, "bonny"), // L1: bonny is the usual spelling; bonnie variant
    ("bore", PartOfSpeech::Verb, "bear"), // L1: past of bear (bore a child, bore the cost); bore (tire) second
    ("bound", PartOfSpeech::Verb, "bind"), // L1: past of bind; bound (leap) rare as a verb
    ("burred", PartOfSpeech::Verb, "burr"), // L1: burr is the common verb (burred r); bur (remove burs) rare
    ("burring", PartOfSpeech::Verb, "burr"), // L1: burr is the common verb (burred r); bur (remove burs) rare
    ("caddied", PartOfSpeech::Verb, "caddie"), // L1: caddie is the golf spelling; caddy variant
    ("caddies", PartOfSpeech::Verb, "caddie"), // L1: caddie is the golf spelling; caddy variant
    ("caddying", PartOfSpeech::Verb, "caddie"), // L1: caddie is the golf spelling; caddy variant
    ("cagier", PartOfSpeech::Adjective, "cagey"), // L1: cagey is the more common spelling; cagy variant
    ("cagiest", PartOfSpeech::Adjective, "cagey"), // L1: cagey is the more common spelling; cagy variant
    ("chevied", PartOfSpeech::Verb, "chivy"), // L1: chevy, chivy, chivvy are variants; WordNet lists chivy
    ("chevies", PartOfSpeech::Verb, "chivy"), // L1: chevy, chivy, chivvy are variants; WordNet lists chivy
    ("chevying", PartOfSpeech::Verb, "chivy"), // L1: chevy, chivy, chivvy are variants; WordNet lists chivy
    ("chivvied", PartOfSpeech::Verb, "chivy"), // L1: spelling variant; WordNet lists chivy
    ("chivvies", PartOfSpeech::Verb, "chivy"), // L1: spelling variant; WordNet lists chivy
    ("chivvying", PartOfSpeech::Verb, "chivy"), // L1: spelling variant; WordNet lists chivy
    ("coiffed", PartOfSpeech::Verb, "coif"),   // L1: coif is the verb; coiffe is a variant
    ("coiffing", PartOfSpeech::Verb, "coif"),  // L1: coif is the verb; coiffe is a variant
    ("conned", PartOfSpeech::Verb, "con"),     // L1: con (swindle) common; conn (steer) rare
    ("conning", PartOfSpeech::Verb, "con"),    // L1: con (swindle) common; conn (steer) rare
    ("coquetted", PartOfSpeech::Verb, "coquet"), // L1: WordNet lists coquet; coquette is the variant
    ("coquetting", PartOfSpeech::Verb, "coquet"), // L1: WordNet lists coquet; coquette is the variant
    ("cuter", PartOfSpeech::Adjective, "cute"),   // L1: comparative of cute, not cut plus er
    ("distilled", PartOfSpeech::Verb, "distill"), // L1: US spelling, doubled l as in the input; distil is British
    ("distilling", PartOfSpeech::Verb, "distill"), // L1: US spelling, doubled l as in the input; distil is British
    ("dopier", PartOfSpeech::Adjective, "dopey"), // L1: dopey is the more common spelling; dopy variant
    ("dopiest", PartOfSpeech::Adjective, "dopey"), // L1: dopey is the more common spelling; dopy variant
    ("dying", PartOfSpeech::Verb, "die"),          // L1: gerund of die; dye makes dyeing
    ("earlier", PartOfSpeech::Adjective, "early"), // L1: comparative of early; earlier as a lemma second
    ("earliest", PartOfSpeech::Adjective, "early"), // L1: superlative of early; earliest as a lemma second
    ("eerier", PartOfSpeech::Adjective, "eerie"),   // L1: eerie is the usual spelling; eery variant
    ("eeriest", PartOfSpeech::Adjective, "eerie"),  // L1: eerie is the usual spelling; eery variant
    ("enrolled", PartOfSpeech::Verb, "enroll"), // L1: US spelling, doubled l as in the input; enrol is British
    ("enrolling", PartOfSpeech::Verb, "enroll"), // L1: US spelling, doubled l as in the input; enrol is British
    ("enthralled", PartOfSpeech::Verb, "enthrall"), // L1: US spelling, doubled l as in the input; enthral is British
    ("enthralling", PartOfSpeech::Verb, "enthrall"), // L1: US spelling, doubled l as in the input; enthral is British
    ("farther", PartOfSpeech::Adverb, "far"),        // L1: comparative of far
    ("feed", PartOfSpeech::Verb, "feed"),            // L1: a lemma; fee plus ed is spurious
    ("fell", PartOfSpeech::Verb, "fall"),            // L1: past of fall; fell (cut down) rare
    ("felt", PartOfSpeech::Verb, "feel"),            // L1: past of feel; felt (make felt) rare
    ("fewer", PartOfSpeech::Adjective, "few"),       // L1: comparative of few
    ("fewest", PartOfSpeech::Adjective, "few"),      // L1: superlative of few
    ("finer", PartOfSpeech::Adjective, "fine"),      // L1: comparative of fine
    ("fitter", PartOfSpeech::Adjective, "fit"),      // L1: comparative of fit
    ("found", PartOfSpeech::Verb, "find"),           // L1: past of find; found (establish) second
    ("fulfilled", PartOfSpeech::Verb, "fulfill"), // L1: US spelling, doubled l as in the input; fulfil is British
    ("fulfilling", PartOfSpeech::Verb, "fulfill"), // L1: US spelling, doubled l as in the input; fulfil is British
    ("further", PartOfSpeech::Adverb, "far"), // L1: comparative of far; further as its own adverb second
    ("greater", PartOfSpeech::Adjective, "great"), // L1: comparative of great
    ("greatest", PartOfSpeech::Adjective, "great"), // L1: superlative of great
    ("ground", PartOfSpeech::Verb, "grind"), // L1: past of grind (ground coffee); the base verb ground is rare
    ("healthier", PartOfSpeech::Adjective, "healthy"), // L1: comparative of healthy
    ("higher", PartOfSpeech::Adjective, "high"), // L1: comparative of high
    ("hinder", PartOfSpeech::Adjective, "hinder"), // L1: lemma in its own right (the hinder part); not a comparative of hind
    ("homier", PartOfSpeech::Adjective, "homey"), // L1: homey is the more common spelling; homy variant
    ("homiest", PartOfSpeech::Adjective, "homey"), // L1: homey is the more common spelling; homy variant
    ("installed", PartOfSpeech::Verb, "install"),  // L1: install; instal is the variant
    ("installing", PartOfSpeech::Verb, "install"), // L1: install; instal is the variant
    ("jigged", PartOfSpeech::Verb, "jig"),         // L1: jig; jigg is a variant
    ("jigging", PartOfSpeech::Verb, "jig"),        // L1: jig; jigg is a variant
    ("kookier", PartOfSpeech::Adjective, "kooky"), // L1: kooky is the usual spelling; kookie variant
    ("kookiest", PartOfSpeech::Adjective, "kooky"), // L1: kooky is the usual spelling; kookie variant
    ("laden", PartOfSpeech::Verb, "lade"),          // L1: participle of lade
    ("larger", PartOfSpeech::Adjective, "large"),   // L1: comparative of large
    ("later", PartOfSpeech::Adjective, "late"),     // L1: comparative of late
    ("latest", PartOfSpeech::Adjective, "late"),    // L1: superlative of late
    ("lay", PartOfSpeech::Verb, "lay"), // L1: base verb (lay the table) outweighs lay as past of lie
    ("lesser", PartOfSpeech::Adjective, "lesser"), // L1: lemma in its own right (the lesser evil); not a plain comparative
    ("littler", PartOfSpeech::Adjective, "little"), // L1: comparative of little
    ("liver", PartOfSpeech::Adjective, "liver"), // L1: spurious comparative of live; keep the word
    ("lower", PartOfSpeech::Adjective, "low"),   // L1: comparative of low
    ("lowest", PartOfSpeech::Adjective, "low"),  // L1: superlative of low
    ("matted", PartOfSpeech::Verb, "mat"),       // L1: mat; matte (give a dull finish) rare
    ("matting", PartOfSpeech::Verb, "mat"),      // L1: mat; matte (give a dull finish) rare
    ("modest", PartOfSpeech::Adjective, "modest"), // L1: spurious superlative of mod; keep the word
    ("netted", PartOfSpeech::Verb, "net"),       // L1: net; nett is a variant
    ("netting", PartOfSpeech::Verb, "net"),      // L1: net; nett is a variant
    ("older", PartOfSpeech::Adjective, "old"),   // L1: comparative of old
    ("outer", PartOfSpeech::Adjective, "outer"), // L1: lemma in its own right (outer layer); not a comparative of out
    ("overlay", PartOfSpeech::Verb, "overlay"), // L1: base verb (overlay a map) outweighs overlay as past of overlie
    ("palled", PartOfSpeech::Verb, "pall"),     // L1: pall (grow dull) common; pal (pal up) rare
    ("palling", PartOfSpeech::Verb, "pall"),    // L1: pall (grow dull) common; pal (pal up) rare
    ("programmed", PartOfSpeech::Verb, "program"), // L1: program; programme is the British noun spelling
    ("programmes", PartOfSpeech::Verb, "program"), // L1: spelling variant; WordNet lists program
    ("programming", PartOfSpeech::Verb, "program"), // L1: program; programme is the British noun spelling
    ("putting", PartOfSpeech::Verb, "put"),         // L1: gerund of put; putt (golf) second
    ("rebound", PartOfSpeech::Verb, "rebound"), // L1: base verb rebound (spring back) outweighs rebound as past of rebind
    ("rent", PartOfSpeech::Verb, "rent"),       // L1: base verb rent outweighs rent as past of rend
    ("rove", PartOfSpeech::Verb, "rove"), // L1: base verb rove (wander); rove as past of reeve is nautical
    ("saw", PartOfSpeech::Verb, "see"),   // L1: past of see; saw (cut with a saw) second
    ("seed", PartOfSpeech::Verb, "seed"), // L1: a lemma; see plus d is spurious
    ("shellacked", PartOfSpeech::Verb, "shellac"), // L1: shellac; shellack is a variant
    ("shellacking", PartOfSpeech::Verb, "shellac"), // L1: shellac; shellack is a variant
    ("sicked", PartOfSpeech::Verb, "sic"), // L1: sic (set a dog on); sick rare as a verb
    ("sicking", PartOfSpeech::Verb, "sic"), // L1: sic (set a dog on); sick rare as a verb
    ("singing", PartOfSpeech::Verb, "sing"), // L1: gerund of sing; singe makes singeing
    ("slew", PartOfSpeech::Verb, "slay"), // L1: past of slay; slew (turn) rare
    ("smaller", PartOfSpeech::Adjective, "small"), // L1: comparative of small
    ("smelt", PartOfSpeech::Verb, "smell"), // L1: past of smell (British); smelt (ore) is the other reading
    ("sonsier", PartOfSpeech::Adjective, "sonsy"), // L1: sonsy is the usual spelling; sonsie variant
    ("sonsiest", PartOfSpeech::Adjective, "sonsy"), // L1: sonsy is the usual spelling; sonsie variant
    ("spat", PartOfSpeech::Verb, "spit"), // L1: past of spit; spat (quarrel) rare as a verb
    ("stymying", PartOfSpeech::Verb, "stymie"), // L1: stymie is the usual spelling; stymy variant
    ("summons", PartOfSpeech::Verb, "summon"), // L1: third person of summon; summons as a verb is rare
    ("swopped", PartOfSpeech::Verb, "swap"),   // L1: swap; swop is the variant
    ("swopping", PartOfSpeech::Verb, "swap"),  // L1: swap; swop is the variant
    ("swops", PartOfSpeech::Verb, "swap"),     // L1: swap; swop is the variant
    ("underlay", PartOfSpeech::Verb, "underlay"), // L1: base verb outweighs underlay as past of underlie
    ("weed", PartOfSpeech::Verb, "weed"),         // L1: a lemma; wee plus d is spurious
    ("whirred", PartOfSpeech::Verb, "whir"),      // L1: spelling variant; WordNet lists whir
    ("whirring", PartOfSpeech::Verb, "whir"),     // L1: spelling variant; WordNet lists whir
    ("whizzed", PartOfSpeech::Verb, "whiz"),      // L1: spelling variant; WordNet lists whiz
    ("whizzes", PartOfSpeech::Verb, "whiz"),      // L1: spelling variant; WordNet lists whiz
    ("whizzing", PartOfSpeech::Verb, "whiz"),     // L1: spelling variant; WordNet lists whiz
    ("worse", PartOfSpeech::Adjective, "bad"),    // L1: comparative of bad
    ("worst", PartOfSpeech::Adjective, "bad"),    // L1: superlative of bad
    ("wound", PartOfSpeech::Verb, "wind"), // L1: past of wind; wound (injure) rare as a base verb
    ("younger", PartOfSpeech::Adjective, "young"), // L1: comparative of young
];

/// `(form, part of speech, lemma)` WordNet form pairs dropped from the lemma
/// form tables: typos, and forms that are not inflections of the lemma. Sorted
/// by `(form, part of speech, lemma)`; the part of speech is never `Noun`
/// (see `EXCLUDED_FORMS` for nouns, whose pairs read `(lemma, form)`).
#[allow(dead_code)] // the generator applies it; the crate reads it only in table tests
pub(crate) static LEMMA_EXCLUDED: &[(&str, PartOfSpeech, &str)] = &[
    // Sorted by byte order of the form, then part of speech, then lemma.
    ("overflown", PartOfSpeech::Verb, "overflow"), // participle of overfly only; overflow makes overflowed
];

/// Modal verbs kept unchanged by third_person_singular. Only can and will
/// are WordNet verbs (preserve in tins, bequeath); the rest are listed so the
/// list is complete. The generator checks that it is sorted and lower case.
pub(crate) static MODALS: &[&str] = &[
    "can", "could", "may", "might", "must", "ought", "shall", "should", "will", "would",
];

/// Listed `(verb, form)` third person singulars. The generator validates
/// the verb lemmas and checks WordNet's forms against these and the rules.
/// A form is a WordNet verb form of the verb, or a policy spelling that
/// [`VERB_EXTRA_FORMS`] lists for the verb as third person singular: the
/// hyphenated verbs that end in a particle inflect their first element
/// ("log-in": "logs-in", as "log in" gives "logs in").
pub(crate) static THIRD_PERSON: &[(&str, &str)] = &[
    ("be", "is"),
    ("degas", "degasses"),
    ("gas", "gasses"),
    ("have", "has"),
    ("log-in", "logs-in"),
    ("matt-up", "matts-up"),
    ("nonplus", "nonplusses"),
    ("quiz", "quizzes"),
    ("white-out", "whites-out"),
    ("whiz", "whizzes"),
];

/// Consonant + `o` verbs that take `-es`. The generator validates the lemmas
/// and requires every verb of that shape to be in O_ES or O_S.
pub(crate) static O_ES: &[&str] = &[
    "barricado",
    "bastinado",
    "bravo",
    "buffalo",
    "dado",
    "do",
    "echo",
    "embargo",
    "forego",
    "forgo",
    "fresco",
    "go",
    "misdo",
    "outdo",
    "outgo",
    "overdo",
    "redo",
    "reecho",
    "stucco",
    "torpedo",
    "undergo",
    "undo",
    "veto",
    "zero",
];

/// Consonant + `o` verbs that take plain `-s`. The generator validates the
/// lemmas and uses this list to refuse an unclassified verb of that shape.
#[allow(dead_code)] // the generator uses it; the runtime needs only O_ES
pub(crate) static O_S: &[&str] = &[
    "bunco",
    "crescendo",
    "decrescendo",
    "demo",
    "disco",
    "ditto",
    "hollo",
    "kayo",
    "lasso",
    "mambo",
    "solo",
    "tango",
    "velcro",
];

/// WordNet `(form, lemma)` rows ending in `s` that are not the lemma's third
/// person singular. The generator validates that every row is still live.
#[allow(dead_code)] // the generator audits it; these remain lemmatization forms
pub(crate) static THIRD_PERSON_EXCLUDED: &[(&str, &str)] = &[
    ("chevies", "chivy"),
    ("chivvies", "chivy"),
    ("co-ordinates", "coordinate"),
    ("programmes", "program"),
    ("swops", "swap"),
    ("tramels", "trammel"),
    ("was", "be"),
];

/// Base form only, for a policy row.
const BASE: VerbForms = VerbForms::BASE;
/// Non-third-person present only, for a policy row.
const PRESENT: VerbForms = VerbForms::PRESENT;
/// Past tense only, for a policy row.
const PAST: VerbForms = VerbForms::PAST;
/// Past participle only, for a policy row.
const PAST_PARTICIPLE: VerbForms = VerbForms::PAST_PARTICIPLE;
/// Past tense and past participle, for a policy row.
const PAST_AND_PARTICIPLE: VerbForms = PAST.union(PAST_PARTICIPLE);
/// Base, present, past and past participle: a zero-change verb's own spelling.
const ZERO_CHANGE: VerbForms = BASE.union(PRESENT).union(PAST_AND_PARTICIPLE);
/// Base, present and past participle, but not past: "come", "run" and their
/// compounds (came, ran).
const ZERO_CHANGE_PARTICIPLE: VerbForms = BASE.union(PRESENT).union(PAST_PARTICIPLE);
/// Base, present and past, but not past participle: "browbeat" (browbeaten).
const ZERO_CHANGE_PAST: VerbForms = BASE.union(PRESENT).union(PAST);
/// Base and present: a spelling variant of the lemma ("co-ordinate").
const BASE_AND_PRESENT: VerbForms = BASE.union(PRESENT);
/// Third person singular only: a spelling variant's `-s` form ("co-ordinates").
const THIRD_PERSON_SINGULAR: VerbForms = VerbForms::THIRD_PERSON_SINGULAR;

/// `(lemma, form, forms)`: what `form` is as a form of the verb `lemma`.
/// Sorted by `(lemma, form)`.
///
/// A row is exact for its pair: `form`, read as a form of `lemma`, has
/// exactly `forms` and nothing the shape rules would add. A lemma with any
/// past or past participle row, here or in [`VERB_EXTRA_FORMS`], loses the
/// regular `-ed` reading, so its regular `-ed` forms need rows too ("show":
/// "showed" and "shown"). `form` is the lemma itself, a WordNet verb form of
/// the lemma, or a regular spelling the suffix rules lead back to it;
/// spellings neither WordNet nor the suffix rules reach go in
/// [`VERB_EXTRA_FORMS`]. The generator checks that
/// every row is live and not redundant, and refuses to write tables while any
/// WordNet verb form is left unexplained.
pub(crate) static VERB_PARTS: &[(&str, &str, VerbForms)] = &[
    // Sorted by byte order of the lemma, then the form.
    ("abide", "abided", PAST_AND_PARTICIPLE),
    ("abide", "abode", PAST_AND_PARTICIPLE), // archaic (dwell)
    ("aby", "abought", PAST_AND_PARTICIPLE), // archaic
    ("aby", "abye", BASE_AND_PRESENT),       // spelling variant
    ("address", "addressed", PAST_AND_PARTICIPLE),
    ("address", "addrest", PAST_AND_PARTICIPLE), // archaic spelling
    ("alight", "alighted", PAST_AND_PARTICIPLE),
    ("arise", "arisen", PAST_PARTICIPLE),
    ("arise", "arose", PAST),
    ("awake", "awaked", PAST_AND_PARTICIPLE),
    ("awake", "awoke", PAST),
    ("awake", "awoken", PAST_PARTICIPLE),
    ("baby-sit", "baby-sat", PAST_AND_PARTICIPLE),
    ("backbite", "backbit", PAST),
    ("backbite", "backbitten", PAST_PARTICIPLE),
    ("backslide", "backslid", PAST_AND_PARTICIPLE),
    ("backslide", "backslidden", PAST_PARTICIPLE),
    ("be", "am", PRESENT),
    ("be", "are", PRESENT),
    ("be", "be", BASE),
    ("be", "been", PAST_PARTICIPLE),
    ("be", "was", PAST),
    ("be", "were", PAST),
    ("bear", "bore", PAST),
    ("bear", "born", PAST_PARTICIPLE),
    ("bear", "borne", PAST_PARTICIPLE),
    ("beat", "beat", ZERO_CHANGE),
    ("beat", "beaten", PAST_PARTICIPLE),
    ("become", "became", PAST),
    ("become", "become", ZERO_CHANGE_PARTICIPLE),
    ("befall", "befallen", PAST_PARTICIPLE),
    ("befall", "befell", PAST),
    ("beget", "begat", PAST), // archaic
    ("beget", "begot", PAST_AND_PARTICIPLE),
    ("beget", "begotten", PAST_PARTICIPLE),
    ("begin", "began", PAST),
    ("begin", "begun", PAST_PARTICIPLE),
    ("behold", "beheld", PAST_AND_PARTICIPLE),
    ("behold", "beholden", PAST_PARTICIPLE), // archaic participle
    ("bend", "bent", PAST_AND_PARTICIPLE),
    ("bereave", "bereaved", PAST_AND_PARTICIPLE),
    ("beseech", "beseeched", PAST_AND_PARTICIPLE),
    ("beseech", "besought", PAST_AND_PARTICIPLE),
    ("beset", "beset", ZERO_CHANGE),
    ("bespeak", "bespoke", PAST_AND_PARTICIPLE),
    ("bespeak", "bespoken", PAST_PARTICIPLE),
    ("bestrew", "bestrewed", PAST_AND_PARTICIPLE),
    ("bestrew", "bestrewn", PAST_PARTICIPLE),
    ("bestride", "bestrid", PAST_AND_PARTICIPLE),
    ("bestride", "bestridden", PAST_PARTICIPLE),
    ("bestride", "bestrode", PAST),
    ("bet", "bet", ZERO_CHANGE),
    ("bet", "betted", PAST_AND_PARTICIPLE),
    ("bethink", "bethought", PAST_AND_PARTICIPLE),
    ("bid", "bade", PAST),              // bid (command)
    ("bid", "bid", ZERO_CHANGE),        // bid (offer)
    ("bid", "bidden", PAST_PARTICIPLE), // bid (command)
    ("bide", "bided", PAST_AND_PARTICIPLE),
    ("bind", "bound", PAST_AND_PARTICIPLE),
    ("bite", "bit", PAST),
    ("bite", "bitten", PAST_PARTICIPLE),
    ("bleed", "bled", PAST_AND_PARTICIPLE),
    ("bless", "blessed", PAST_AND_PARTICIPLE),
    ("bless", "blest", PAST_AND_PARTICIPLE), // archaic
    ("blow", "blew", PAST),
    ("blow", "blown", PAST_PARTICIPLE),
    ("break", "broke", PAST),
    ("break", "broken", PAST_PARTICIPLE),
    ("breed", "bred", PAST_AND_PARTICIPLE),
    ("bring", "brought", PAST_AND_PARTICIPLE),
    ("broadcast", "broadcast", ZERO_CHANGE),
    ("broadcast", "broadcasted", PAST_AND_PARTICIPLE),
    ("browbeat", "browbeat", ZERO_CHANGE_PAST),
    ("browbeat", "browbeaten", PAST_PARTICIPLE),
    ("build", "built", PAST_AND_PARTICIPLE),
    ("burn", "burned", PAST_AND_PARTICIPLE),
    ("burn", "burnt", PAST_AND_PARTICIPLE),
    ("burst", "burst", ZERO_CHANGE),
    ("bust", "bust", ZERO_CHANGE),
    ("bust", "busted", PAST_AND_PARTICIPLE),
    ("buy", "bought", PAST_AND_PARTICIPLE),
    ("by-bid", "by-bid", ZERO_CHANGE),
    ("bypass", "bypassed", PAST_AND_PARTICIPLE),
    ("bypass", "bypast", PAST_AND_PARTICIPLE), // archaic spelling
    ("can", "cans", THIRD_PERSON_SINGULAR), // lexical can (preserve in tins); the modal has no -s
    ("cast", "cast", ZERO_CHANGE),
    ("catch", "caught", PAST_AND_PARTICIPLE),
    ("chide", "chid", PAST_AND_PARTICIPLE), // archaic
    ("chide", "chidden", PAST_PARTICIPLE),  // archaic
    ("chide", "chided", PAST_AND_PARTICIPLE),
    ("chivy", "chevies", THIRD_PERSON_SINGULAR), // spelling variant
    ("chivy", "chivvies", THIRD_PERSON_SINGULAR), // spelling variant
    ("choose", "chose", PAST),
    ("choose", "chosen", PAST_PARTICIPLE),
    ("clear-cut", "clear-cut", ZERO_CHANGE),
    ("cleave", "cleaved", PAST_AND_PARTICIPLE),
    ("cleave", "cleft", PAST_AND_PARTICIPLE),
    ("cleave", "clove", PAST),
    ("cleave", "cloven", PAST_PARTICIPLE),
    ("cling", "clung", PAST_AND_PARTICIPLE),
    ("clothe", "clad", PAST_AND_PARTICIPLE),
    ("clothe", "clothed", PAST_AND_PARTICIPLE),
    ("colorcast", "colorcast", ZERO_CHANGE),
    ("come", "came", PAST),
    ("come", "come", ZERO_CHANGE_PARTICIPLE),
    ("coordinate", "co-ordinate", BASE_AND_PRESENT), // spelling variant
    ("coordinate", "co-ordinates", THIRD_PERSON_SINGULAR), // spelling variant
    ("copyread", "copyread", ZERO_CHANGE),
    ("cost", "cost", ZERO_CHANGE),
    ("cost", "costed", PAST_AND_PARTICIPLE), // estimate the cost
    ("countersink", "countersank", PAST),
    ("countersink", "countersunk", PAST_AND_PARTICIPLE),
    ("creep", "crept", PAST_AND_PARTICIPLE),
    ("crossbreed", "crossbred", PAST_AND_PARTICIPLE),
    ("crosscut", "crosscut", ZERO_CHANGE),
    ("curse", "cursed", PAST_AND_PARTICIPLE),
    ("curse", "curst", PAST_AND_PARTICIPLE), // archaic
    ("cut", "cut", ZERO_CHANGE),
    ("daydream", "daydreamed", PAST_AND_PARTICIPLE),
    ("deal", "dealt", PAST_AND_PARTICIPLE),
    ("dig", "dug", PAST_AND_PARTICIPLE),
    ("dispread", "dispread", ZERO_CHANGE),
    ("disprove", "disproved", PAST_AND_PARTICIPLE),
    ("dive", "dived", PAST_AND_PARTICIPLE),
    ("dive", "dove", PAST),
    ("do", "did", PAST),
    ("do", "done", PAST_PARTICIPLE),
    ("draw", "drawn", PAST_PARTICIPLE),
    ("draw", "drew", PAST),
    ("dream", "dreamed", PAST_AND_PARTICIPLE),
    ("dream", "dreamt", PAST_AND_PARTICIPLE),
    ("drink", "drank", PAST),
    ("drink", "drunk", PAST_PARTICIPLE),
    ("drive", "driven", PAST_PARTICIPLE),
    ("drive", "drove", PAST),
    ("dwell", "dwelled", PAST_AND_PARTICIPLE),
    ("dwell", "dwelt", PAST_AND_PARTICIPLE),
    ("eat", "ate", PAST),
    ("eat", "eaten", PAST_PARTICIPLE),
    ("fall", "fallen", PAST_PARTICIPLE),
    ("fall", "fell", PAST),
    ("feed", "fed", PAST_AND_PARTICIPLE),
    ("feel", "felt", PAST_AND_PARTICIPLE),
    ("fight", "fought", PAST_AND_PARTICIPLE),
    ("find", "found", PAST_AND_PARTICIPLE),
    ("fit", "fit", ZERO_CHANGE),
    ("fit", "fitted", PAST_AND_PARTICIPLE),
    ("flee", "fled", PAST_AND_PARTICIPLE),
    ("fling", "flung", PAST_AND_PARTICIPLE),
    ("floodlight", "floodlighted", PAST_AND_PARTICIPLE),
    ("floodlight", "floodlit", PAST_AND_PARTICIPLE),
    ("fly", "flew", PAST),
    ("fly", "flied", PAST_AND_PARTICIPLE), // baseball (hit a fly)
    ("fly", "flown", PAST_PARTICIPLE),
    ("forbear", "forbore", PAST),
    ("forbear", "forborne", PAST_PARTICIPLE),
    ("forbid", "forbad", PAST),
    ("forbid", "forbade", PAST),
    ("forbid", "forbidden", PAST_PARTICIPLE),
    ("force-feed", "force-fed", PAST_AND_PARTICIPLE),
    ("forecast", "forecast", ZERO_CHANGE),
    ("forecast", "forecasted", PAST_AND_PARTICIPLE),
    ("forego", "foregone", PAST_PARTICIPLE),
    ("forego", "forewent", PAST),
    ("foreknow", "foreknew", PAST),
    ("foreknow", "foreknown", PAST_PARTICIPLE),
    ("foresee", "foresaw", PAST),
    ("foresee", "foreseen", PAST_PARTICIPLE),
    ("foreshow", "foreshowed", PAST_AND_PARTICIPLE),
    ("foreshow", "foreshown", PAST_PARTICIPLE),
    ("foretell", "foretold", PAST_AND_PARTICIPLE),
    ("forget", "forgot", PAST),
    ("forget", "forgotten", PAST_PARTICIPLE),
    ("forgive", "forgave", PAST),
    ("forgive", "forgiven", PAST_PARTICIPLE),
    ("forgo", "forgone", PAST_PARTICIPLE),
    ("forgo", "forwent", PAST),
    ("forsake", "forsaken", PAST_PARTICIPLE),
    ("forsake", "forsook", PAST),
    ("forswear", "forswore", PAST),
    ("forswear", "forsworn", PAST_PARTICIPLE),
    ("freeze", "froze", PAST),
    ("freeze", "frozen", PAST_PARTICIPLE),
    ("gainsay", "gainsaid", PAST_AND_PARTICIPLE),
    ("geld", "gelded", PAST_AND_PARTICIPLE),
    ("geld", "gelt", PAST_AND_PARTICIPLE), // archaic
    ("get", "got", PAST_AND_PARTICIPLE),
    ("get", "gotten", PAST_PARTICIPLE),
    ("ghostwrite", "ghostwritten", PAST_PARTICIPLE),
    ("ghostwrite", "ghostwrote", PAST),
    ("gild", "gilded", PAST_AND_PARTICIPLE),
    ("gild", "gilt", PAST_AND_PARTICIPLE),
    ("gin", "gan", PAST), // archaic (gin, begin)
    ("gin", "ginned", PAST_AND_PARTICIPLE),
    ("gird", "girded", PAST_AND_PARTICIPLE),
    ("gird", "girt", PAST_AND_PARTICIPLE),
    ("give", "gave", PAST),
    ("give", "given", PAST_PARTICIPLE),
    ("gnaw", "gnawed", PAST_AND_PARTICIPLE),
    ("gnaw", "gnawn", PAST_PARTICIPLE),
    ("go", "gone", PAST_PARTICIPLE),
    ("go", "went", PAST),
    ("grave", "graved", PAST_AND_PARTICIPLE),
    ("grave", "graven", PAST_PARTICIPLE),
    ("greenlight", "greenlighted", PAST_AND_PARTICIPLE),
    ("grind", "ground", PAST_AND_PARTICIPLE),
    ("grip", "gripped", PAST_AND_PARTICIPLE),
    ("grip", "gript", PAST_AND_PARTICIPLE), // archaic
    ("grow", "grew", PAST),
    ("grow", "grown", PAST_PARTICIPLE),
    ("hamstring", "hamstrung", PAST_AND_PARTICIPLE),
    ("hang", "hanged", PAST_AND_PARTICIPLE), // kill by hanging
    ("hang", "hung", PAST_AND_PARTICIPLE),
    ("have", "had", PAST_AND_PARTICIPLE),
    ("hear", "heard", PAST_AND_PARTICIPLE),
    ("heave", "heaved", PAST_AND_PARTICIPLE),
    ("heave", "hove", PAST_AND_PARTICIPLE), // nautical
    ("hew", "hewed", PAST_AND_PARTICIPLE),
    ("hew", "hewn", PAST_PARTICIPLE),
    ("hide", "hid", PAST),
    ("hide", "hidden", PAST_PARTICIPLE),
    ("hit", "hit", ZERO_CHANGE),
    ("hold", "held", PAST_AND_PARTICIPLE),
    ("hurt", "hurt", ZERO_CHANGE),
    ("indwell", "indwelled", PAST_AND_PARTICIPLE),
    ("indwell", "indwelt", PAST_AND_PARTICIPLE),
    ("inlay", "inlaid", PAST_AND_PARTICIPLE),
    ("input", "input", ZERO_CHANGE),
    ("input", "inputted", PAST_AND_PARTICIPLE),
    ("inset", "inset", ZERO_CHANGE),
    ("inset", "insetted", PAST_AND_PARTICIPLE),
    ("interbreed", "interbred", PAST_AND_PARTICIPLE),
    ("interweave", "interweaved", PAST_AND_PARTICIPLE),
    ("interweave", "interwove", PAST),
    ("interweave", "interwoven", PAST_PARTICIPLE),
    ("inweave", "inweaved", PAST_AND_PARTICIPLE),
    ("inweave", "inwove", PAST),
    ("inweave", "inwoven", PAST_PARTICIPLE),
    ("keep", "kept", PAST_AND_PARTICIPLE),
    ("kneel", "kneeled", PAST_AND_PARTICIPLE),
    ("kneel", "knelt", PAST_AND_PARTICIPLE),
    ("knit", "knit", ZERO_CHANGE),
    ("knit", "knitted", PAST_AND_PARTICIPLE),
    ("know", "knew", PAST),
    ("know", "known", PAST_PARTICIPLE),
    ("lade", "laded", PAST_AND_PARTICIPLE),
    ("lade", "laden", PAST_PARTICIPLE),
    ("lay", "laid", PAST_AND_PARTICIPLE),
    ("lead", "led", PAST_AND_PARTICIPLE),
    ("lean", "leaned", PAST_AND_PARTICIPLE),
    ("lean", "leant", PAST_AND_PARTICIPLE),
    ("leap", "leaped", PAST_AND_PARTICIPLE),
    ("leap", "leapt", PAST_AND_PARTICIPLE),
    ("learn", "learned", PAST_AND_PARTICIPLE),
    ("learn", "learnt", PAST_AND_PARTICIPLE),
    ("leave", "left", PAST_AND_PARTICIPLE),
    ("lend", "lent", PAST_AND_PARTICIPLE),
    ("let", "let", ZERO_CHANGE),
    ("lie", "lain", PAST_PARTICIPLE),
    ("lie", "lay", PAST),
    ("lie", "lied", PAST_AND_PARTICIPLE), // lie (tell a lie) is regular; lie (recline) is not
    ("light", "lighted", PAST_AND_PARTICIPLE),
    ("light", "lit", PAST_AND_PARTICIPLE),
    ("lip-read", "lip-read", ZERO_CHANGE),
    ("lipread", "lipread", ZERO_CHANGE),
    ("lose", "lost", PAST_AND_PARTICIPLE),
    ("make", "made", PAST_AND_PARTICIPLE),
    ("mean", "meant", PAST_AND_PARTICIPLE),
    ("meet", "met", PAST_AND_PARTICIPLE),
    ("melt", "melted", PAST_AND_PARTICIPLE),
    ("melt", "molten", PAST_PARTICIPLE), // archaic participle
    ("miscast", "miscast", ZERO_CHANGE),
    ("misdeal", "misdealt", PAST_AND_PARTICIPLE),
    ("misgive", "misgave", PAST),
    ("misgive", "misgiven", PAST_PARTICIPLE),
    ("mislay", "mislaid", PAST_AND_PARTICIPLE),
    ("mislead", "misled", PAST_AND_PARTICIPLE),
    ("misread", "misread", ZERO_CHANGE),
    ("misspell", "misspelled", PAST_AND_PARTICIPLE),
    ("misspell", "misspelt", PAST_AND_PARTICIPLE),
    ("misspend", "misspent", PAST_AND_PARTICIPLE),
    ("mistake", "mistaken", PAST_PARTICIPLE),
    ("mistake", "mistook", PAST),
    ("misunderstand", "misunderstood", PAST_AND_PARTICIPLE),
    ("mow", "mowed", PAST_AND_PARTICIPLE),
    ("mow", "mown", PAST_PARTICIPLE),
    ("nosedive", "nosedived", PAST_AND_PARTICIPLE),
    ("offset", "offset", ZERO_CHANGE),
    ("outbid", "outbid", ZERO_CHANGE),
    ("outbid", "outbidden", PAST_PARTICIPLE),
    ("outdo", "outdid", PAST),
    ("outdo", "outdone", PAST_PARTICIPLE),
    ("outdraw", "outdrawn", PAST_PARTICIPLE),
    ("outdraw", "outdrew", PAST),
    ("outfight", "outfought", PAST_AND_PARTICIPLE),
    ("outgo", "outgone", PAST_PARTICIPLE),
    ("outgo", "outwent", PAST),
    ("outgrow", "outgrew", PAST),
    ("outgrow", "outgrown", PAST_PARTICIPLE),
    ("output", "output", ZERO_CHANGE),
    ("output", "outputted", PAST_AND_PARTICIPLE),
    ("outride", "outridden", PAST_PARTICIPLE),
    ("outride", "outrode", PAST),
    ("outrun", "outran", PAST),
    ("outrun", "outrun", ZERO_CHANGE_PARTICIPLE),
    ("outsell", "outsold", PAST_AND_PARTICIPLE),
    ("outshine", "outshined", PAST_AND_PARTICIPLE),
    ("outshine", "outshone", PAST_AND_PARTICIPLE),
    ("outwear", "outwore", PAST),
    ("outwear", "outworn", PAST_PARTICIPLE),
    ("overbear", "overbore", PAST),
    ("overbear", "overborne", PAST_PARTICIPLE),
    ("overbid", "overbid", ZERO_CHANGE),
    ("overbid", "overbidden", PAST_PARTICIPLE),
    ("overcast", "overcast", ZERO_CHANGE),
    ("overcome", "overcame", PAST),
    ("overcome", "overcome", ZERO_CHANGE_PARTICIPLE),
    ("overdo", "overdid", PAST),
    ("overdo", "overdone", PAST_PARTICIPLE),
    ("overdraw", "overdrawn", PAST_PARTICIPLE),
    ("overdraw", "overdrew", PAST),
    ("overdrive", "overdriven", PAST_PARTICIPLE),
    ("overdrive", "overdrove", PAST),
    ("overfly", "overflew", PAST),
    ("overfly", "overflown", PAST_PARTICIPLE),
    ("overgrow", "overgrew", PAST),
    ("overgrow", "overgrown", PAST_PARTICIPLE),
    ("overhang", "overhung", PAST_AND_PARTICIPLE),
    ("overhear", "overheard", PAST_AND_PARTICIPLE),
    ("overlay", "overlaid", PAST_AND_PARTICIPLE),
    ("overleap", "overleaped", PAST_AND_PARTICIPLE),
    ("overlie", "overlain", PAST_PARTICIPLE),
    ("overlie", "overlay", PAST),
    ("overpay", "overpaid", PAST_AND_PARTICIPLE),
    ("override", "overridden", PAST_PARTICIPLE),
    ("override", "overrode", PAST),
    ("overrun", "overran", PAST),
    ("overrun", "overrun", ZERO_CHANGE_PARTICIPLE),
    ("oversee", "oversaw", PAST),
    ("oversee", "overseen", PAST_PARTICIPLE),
    ("oversew", "oversewed", PAST_AND_PARTICIPLE),
    ("oversew", "oversewn", PAST_PARTICIPLE),
    ("overshoot", "overshot", PAST_AND_PARTICIPLE),
    ("oversleep", "overslept", PAST_AND_PARTICIPLE),
    ("overspend", "overspent", PAST_AND_PARTICIPLE),
    ("overspread", "overspread", ZERO_CHANGE),
    ("overtake", "overtaken", PAST_PARTICIPLE),
    ("overtake", "overtook", PAST),
    ("overthrow", "overthrew", PAST),
    ("overthrow", "overthrown", PAST_PARTICIPLE),
    ("overwrite", "overwritten", PAST_PARTICIPLE),
    ("overwrite", "overwrote", PAST),
    ("partake", "partaken", PAST_PARTICIPLE),
    ("partake", "partook", PAST),
    ("pay", "paid", PAST_AND_PARTICIPLE),
    ("pen", "penned", PAST_AND_PARTICIPLE),
    ("pen", "pent", PAST_AND_PARTICIPLE), // archaic (pen in, enclose)
    ("plead", "pleaded", PAST_AND_PARTICIPLE),
    ("plead", "pled", PAST_AND_PARTICIPLE),
    ("podcast", "podcast", ZERO_CHANGE),
    ("podcast", "podcasted", PAST_AND_PARTICIPLE),
    ("prepay", "prepaid", PAST_AND_PARTICIPLE),
    ("program", "programmes", THIRD_PERSON_SINGULAR), // spelling variant (programme)
    ("proofread", "proofread", ZERO_CHANGE),
    ("prove", "proved", PAST_AND_PARTICIPLE),
    ("prove", "proven", PAST_PARTICIPLE),
    ("put", "put", ZERO_CHANGE),
    ("quick-freeze", "quick-froze", PAST),
    ("quick-freeze", "quick-frozen", PAST_PARTICIPLE),
    ("quit", "quit", ZERO_CHANGE),
    ("quit", "quitted", PAST_AND_PARTICIPLE),
    ("read", "read", ZERO_CHANGE),
    ("reave", "reaved", PAST_AND_PARTICIPLE),
    ("reave", "reft", PAST_AND_PARTICIPLE), // archaic
    ("rebroadcast", "rebroadcast", ZERO_CHANGE),
    ("rebroadcast", "rebroadcasted", PAST_AND_PARTICIPLE),
    ("rebuild", "rebuilt", PAST_AND_PARTICIPLE),
    ("recast", "recast", ZERO_CHANGE),
    ("redo", "redid", PAST),
    ("redo", "redone", PAST_PARTICIPLE),
    ("reeve", "reeved", PAST_AND_PARTICIPLE),
    ("reeve", "rove", PAST_AND_PARTICIPLE),
    ("rehear", "reheard", PAST_AND_PARTICIPLE),
    ("remake", "remade", PAST_AND_PARTICIPLE),
    ("rend", "rent", PAST_AND_PARTICIPLE),
    ("render-set", "render-set", ZERO_CHANGE),
    ("repay", "repaid", PAST_AND_PARTICIPLE),
    ("reread", "reread", ZERO_CHANGE),
    ("rerun", "reran", PAST),
    ("rerun", "rerun", ZERO_CHANGE_PARTICIPLE),
    ("reset", "reset", ZERO_CHANGE),
    ("resew", "resewed", PAST_AND_PARTICIPLE),
    ("resew", "resewn", PAST_PARTICIPLE),
    ("retake", "retaken", PAST_PARTICIPLE),
    ("retake", "retook", PAST),
    ("retell", "retold", PAST_AND_PARTICIPLE),
    ("rethink", "rethought", PAST_AND_PARTICIPLE),
    ("rewind", "rewound", PAST_AND_PARTICIPLE),
    ("rewrite", "rewritten", PAST_PARTICIPLE),
    ("rewrite", "rewrote", PAST),
    ("rid", "rid", ZERO_CHANGE),
    ("rid", "ridded", PAST_AND_PARTICIPLE),
    ("ride", "ridden", PAST_PARTICIPLE),
    ("ride", "rode", PAST),
    ("ring", "rang", PAST),
    ("ring", "ringed", PAST_AND_PARTICIPLE), // encircle; attach a ring
    ("ring", "rung", PAST_PARTICIPLE),
    ("rise", "risen", PAST_PARTICIPLE),
    ("rise", "rose", PAST),
    ("rive", "rived", PAST_AND_PARTICIPLE),
    ("rive", "riven", PAST_PARTICIPLE),
    ("rough-hew", "rough-hewed", PAST_AND_PARTICIPLE),
    ("rough-hew", "rough-hewn", PAST_PARTICIPLE),
    ("roughcast", "roughcast", ZERO_CHANGE),
    ("run", "ran", PAST),
    ("run", "run", ZERO_CHANGE_PARTICIPLE),
    ("saw", "sawed", PAST_AND_PARTICIPLE),
    ("saw", "sawn", PAST_PARTICIPLE),
    ("say", "said", PAST_AND_PARTICIPLE),
    ("see", "saw", PAST),
    ("see", "seen", PAST_PARTICIPLE),
    ("seek", "sought", PAST_AND_PARTICIPLE),
    ("sell", "sold", PAST_AND_PARTICIPLE),
    ("send", "sent", PAST_AND_PARTICIPLE),
    ("set", "set", ZERO_CHANGE),
    ("sew", "sewed", PAST_AND_PARTICIPLE),
    ("sew", "sewn", PAST_PARTICIPLE),
    ("shake", "shaken", PAST_PARTICIPLE),
    ("shake", "shook", PAST),
    ("shave", "shaved", PAST_AND_PARTICIPLE),
    ("shave", "shaven", PAST_PARTICIPLE),
    ("shear", "sheared", PAST_AND_PARTICIPLE),
    ("shed", "shed", ZERO_CHANGE),
    ("shew", "shewed", PAST_AND_PARTICIPLE),
    ("shew", "shewn", PAST_PARTICIPLE),
    ("shine", "shined", PAST_AND_PARTICIPLE), // make (a surface) shine
    ("shine", "shone", PAST_AND_PARTICIPLE),
    ("shit", "shat", PAST_AND_PARTICIPLE),
    ("shit", "shit", ZERO_CHANGE),
    ("shit", "shitted", PAST_AND_PARTICIPLE),
    ("shoe", "shod", PAST_AND_PARTICIPLE),
    ("shoe", "shoed", PAST_AND_PARTICIPLE),
    ("shoot", "shot", PAST_AND_PARTICIPLE),
    ("show", "showed", PAST_AND_PARTICIPLE),
    ("show", "shown", PAST_PARTICIPLE),
    ("shrink", "shrank", PAST),
    ("shrink", "shrunk", PAST_AND_PARTICIPLE),
    ("shrink", "shrunken", PAST_PARTICIPLE),
    ("shrive", "shrived", PAST_AND_PARTICIPLE),
    ("shrive", "shriven", PAST_PARTICIPLE),
    ("shrive", "shrove", PAST),
    ("shut", "shut", ZERO_CHANGE),
    ("sight-read", "sight-read", ZERO_CHANGE),
    ("sightread", "sightread", ZERO_CHANGE),
    ("sightsee", "sightsaw", PAST),
    ("sightsee", "sightseen", PAST_PARTICIPLE),
    ("sing", "sang", PAST),
    ("sing", "sung", PAST_PARTICIPLE),
    ("sink", "sank", PAST),
    ("sink", "sunk", PAST_AND_PARTICIPLE),
    ("sink", "sunken", PAST_PARTICIPLE),
    ("sit", "sat", PAST_AND_PARTICIPLE),
    ("ski", "ski'd", PAST_AND_PARTICIPLE),
    ("ski", "skied", PAST_AND_PARTICIPLE),
    ("skydive", "skydived", PAST_AND_PARTICIPLE),
    ("skydive", "skydove", PAST),
    ("slay", "slain", PAST_PARTICIPLE),
    ("slay", "slayed", PAST_AND_PARTICIPLE),
    ("slay", "slew", PAST),
    ("sleep", "slept", PAST_AND_PARTICIPLE),
    ("slide", "slid", PAST_AND_PARTICIPLE),
    ("slide", "slidden", PAST_PARTICIPLE), // archaic
    ("sling", "slung", PAST_AND_PARTICIPLE),
    ("slink", "slinked", PAST_AND_PARTICIPLE),
    ("slink", "slunk", PAST_AND_PARTICIPLE),
    ("slit", "slit", ZERO_CHANGE),
    ("smell", "smelled", PAST_AND_PARTICIPLE),
    ("smell", "smelt", PAST_AND_PARTICIPLE),
    ("smite", "smit", PAST_PARTICIPLE), // archaic
    ("smite", "smitten", PAST_PARTICIPLE),
    ("smite", "smote", PAST),
    ("sneak", "sneaked", PAST_AND_PARTICIPLE),
    ("sneak", "snuck", PAST_AND_PARTICIPLE),
    ("sow", "sowed", PAST_AND_PARTICIPLE),
    ("sow", "sown", PAST_PARTICIPLE),
    ("speak", "spoke", PAST),
    ("speak", "spoken", PAST_PARTICIPLE),
    ("speech-read", "speech-read", ZERO_CHANGE),
    ("speed", "sped", PAST_AND_PARTICIPLE),
    ("speed", "speeded", PAST_AND_PARTICIPLE),
    ("spell", "spelled", PAST_AND_PARTICIPLE),
    ("spell", "spelt", PAST_AND_PARTICIPLE),
    ("spellbind", "spellbound", PAST_AND_PARTICIPLE),
    ("spend", "spent", PAST_AND_PARTICIPLE),
    ("spill", "spilled", PAST_AND_PARTICIPLE),
    ("spill", "spilt", PAST_AND_PARTICIPLE),
    ("spin", "spun", PAST_AND_PARTICIPLE),
    ("spit", "spat", PAST_AND_PARTICIPLE),
    ("spit", "spit", ZERO_CHANGE),
    ("spit", "spitted", PAST_AND_PARTICIPLE), // drive a skewer through
    ("split", "split", ZERO_CHANGE),
    ("spoil", "spoiled", PAST_AND_PARTICIPLE),
    ("spoil", "spoilt", PAST_AND_PARTICIPLE),
    ("sportscast", "sportscast", ZERO_CHANGE),
    ("spotlight", "spotlighted", PAST_AND_PARTICIPLE),
    ("spotlight", "spotlit", PAST_AND_PARTICIPLE),
    ("spread", "spread", ZERO_CHANGE),
    ("spring", "sprang", PAST),
    ("spring", "sprung", PAST_AND_PARTICIPLE),
    ("squeegee", "squilgee", BASE_AND_PRESENT), // spelling variant
    ("stand", "stood", PAST_AND_PARTICIPLE),
    ("stave", "staved", PAST_AND_PARTICIPLE),
    ("stave", "stove", PAST_AND_PARTICIPLE),
    ("steal", "stole", PAST),
    ("steal", "stolen", PAST_PARTICIPLE),
    ("stick", "stuck", PAST_AND_PARTICIPLE),
    ("sting", "stung", PAST_AND_PARTICIPLE),
    ("stink", "stank", PAST),
    ("stink", "stunk", PAST_AND_PARTICIPLE),
    ("strew", "strewed", PAST_AND_PARTICIPLE),
    ("strew", "strewn", PAST_PARTICIPLE),
    ("stride", "stridden", PAST_PARTICIPLE),
    ("stride", "strode", PAST),
    ("strike", "struck", PAST_AND_PARTICIPLE),
    ("string", "strung", PAST_AND_PARTICIPLE),
    ("strive", "strived", PAST_AND_PARTICIPLE),
    ("strive", "striven", PAST_PARTICIPLE),
    ("strive", "strove", PAST),
    ("sublet", "sublet", ZERO_CHANGE),
    ("sunburn", "sunburned", PAST_AND_PARTICIPLE),
    ("swap", "swops", THIRD_PERSON_SINGULAR), // spelling variant (swop)
    ("swear", "swore", PAST),
    ("swear", "sworn", PAST_PARTICIPLE),
    ("sweat", "sweat", ZERO_CHANGE),
    ("sweat", "sweated", PAST_AND_PARTICIPLE),
    ("sweep", "swept", PAST_AND_PARTICIPLE),
    ("swell", "swelled", PAST_AND_PARTICIPLE),
    ("swell", "swollen", PAST_PARTICIPLE),
    ("swim", "swam", PAST),
    ("swim", "swum", PAST_PARTICIPLE),
    ("swing", "swung", PAST_AND_PARTICIPLE),
    ("switch-hit", "switch-hit", ZERO_CHANGE),
    ("take", "taken", PAST_PARTICIPLE),
    ("take", "took", PAST),
    ("teach", "taught", PAST_AND_PARTICIPLE),
    ("tear", "teared", PAST_AND_PARTICIPLE), // fill with or shed tears
    ("tear", "tore", PAST),
    ("tear", "torn", PAST_PARTICIPLE),
    ("telecast", "telecast", ZERO_CHANGE),
    ("telecast", "telecasted", PAST_AND_PARTICIPLE),
    ("tell", "told", PAST_AND_PARTICIPLE),
    ("think", "thought", PAST_AND_PARTICIPLE),
    ("thrive", "thrived", PAST_AND_PARTICIPLE),
    ("thrive", "thriven", PAST_PARTICIPLE),
    ("thrive", "throve", PAST),
    ("throw", "threw", PAST),
    ("throw", "thrown", PAST_PARTICIPLE),
    ("thrust", "thrust", ZERO_CHANGE),
    ("trammel", "tramels", THIRD_PERSON_SINGULAR), // spelling variant (tramel)
    ("transfix", "transfixed", PAST_AND_PARTICIPLE),
    ("transfix", "transfixt", PAST_AND_PARTICIPLE), // archaic spelling
    ("transship", "tranship", BASE_AND_PRESENT),    // spelling variant
    ("tread", "trod", PAST_AND_PARTICIPLE),
    ("tread", "trodden", PAST_PARTICIPLE),
    ("typecast", "typecast", ZERO_CHANGE),
    ("typeset", "typeset", ZERO_CHANGE),
    ("typewrite", "typewritten", PAST_PARTICIPLE),
    ("typewrite", "typewrote", PAST),
    ("unbend", "unbent", PAST_AND_PARTICIPLE),
    ("unbind", "unbound", PAST_AND_PARTICIPLE),
    ("unclothe", "unclad", PAST_AND_PARTICIPLE),
    ("unclothe", "unclothed", PAST_AND_PARTICIPLE),
    ("underbid", "underbid", ZERO_CHANGE),
    ("undercut", "undercut", ZERO_CHANGE),
    ("undergird", "undergirded", PAST_AND_PARTICIPLE),
    ("undergird", "undergirt", PAST_AND_PARTICIPLE),
    ("undergo", "undergone", PAST_PARTICIPLE),
    ("undergo", "underwent", PAST),
    ("underlay", "underlaid", PAST_AND_PARTICIPLE),
    ("underlie", "underlain", PAST_PARTICIPLE),
    ("underlie", "underlay", PAST),
    ("underpay", "underpaid", PAST_AND_PARTICIPLE),
    ("underrun", "underrun", ZERO_CHANGE_PARTICIPLE),
    ("undersell", "undersold", PAST_AND_PARTICIPLE),
    ("undershoot", "undershot", PAST_AND_PARTICIPLE),
    ("understand", "understood", PAST_AND_PARTICIPLE),
    ("undertake", "undertaken", PAST_PARTICIPLE),
    ("undertake", "undertook", PAST),
    ("underwrite", "underwritten", PAST_PARTICIPLE),
    ("underwrite", "underwrote", PAST),
    ("undo", "undid", PAST),
    ("undo", "undone", PAST_PARTICIPLE),
    ("unfreeze", "unfroze", PAST),
    ("unfreeze", "unfrozen", PAST_PARTICIPLE),
    ("unlade", "unladed", PAST_AND_PARTICIPLE),
    ("unlearn", "unlearned", PAST_AND_PARTICIPLE),
    ("unlearn", "unlearnt", PAST_AND_PARTICIPLE),
    ("unmake", "unmade", PAST_AND_PARTICIPLE),
    ("unsay", "unsaid", PAST_AND_PARTICIPLE),
    ("unstring", "unstrung", PAST_AND_PARTICIPLE),
    ("unteach", "untaught", PAST_AND_PARTICIPLE),
    ("unweave", "unweaved", PAST_AND_PARTICIPLE),
    ("unwind", "unwound", PAST_AND_PARTICIPLE),
    ("upheave", "upheaved", PAST_AND_PARTICIPLE),
    ("upheave", "uphove", PAST_AND_PARTICIPLE), // archaic
    ("uphold", "upheld", PAST_AND_PARTICIPLE),
    ("uprise", "uprisen", PAST_PARTICIPLE),
    ("uprise", "uprose", PAST),
    ("upset", "upset", ZERO_CHANGE),
    ("wake", "waked", PAST_AND_PARTICIPLE),
    ("wake", "woke", PAST),
    ("wake", "woken", PAST_PARTICIPLE),
    ("waylay", "waylaid", PAST_AND_PARTICIPLE),
    ("wear", "wore", PAST),
    ("wear", "worn", PAST_PARTICIPLE),
    ("weave", "weaved", PAST_AND_PARTICIPLE), // sway, zigzag
    ("weave", "wove", PAST),
    ("weave", "woven", PAST_PARTICIPLE),
    ("wed", "wed", ZERO_CHANGE),
    ("wed", "wedded", PAST_AND_PARTICIPLE),
    ("weep", "wept", PAST_AND_PARTICIPLE),
    ("wet", "wet", ZERO_CHANGE),
    ("wet", "wetted", PAST_AND_PARTICIPLE),
    ("whipsaw", "whipsawed", PAST_AND_PARTICIPLE),
    ("whipsaw", "whipsawn", PAST_PARTICIPLE),
    ("will", "wills", THIRD_PERSON_SINGULAR), // lexical will (bequeath); the modal has no -s
    ("win", "won", PAST_AND_PARTICIPLE),
    ("wind", "winded", PAST_AND_PARTICIPLE), // catch the scent of
    ("wind", "wound", PAST_AND_PARTICIPLE),
    ("withdraw", "withdrawn", PAST_PARTICIPLE),
    ("withdraw", "withdrew", PAST),
    ("withhold", "withheld", PAST_AND_PARTICIPLE),
    ("withstand", "withstood", PAST_AND_PARTICIPLE),
    ("work", "worked", PAST_AND_PARTICIPLE),
    ("work", "wrought", PAST_AND_PARTICIPLE),
    ("wring", "wrung", PAST_AND_PARTICIPLE),
    ("write", "written", PAST_PARTICIPLE),
    ("write", "wrote", PAST),
];

/// `(form, lemma, forms)`: verb forms Open English WordNet does not list,
/// added by policy. Sorted by `(form, lemma)`.
///
/// This is an extension layer over the generated tables, which stay
/// WordNet-only: these rows are hand-written, Apache-2.0 policy code. A row
/// makes `lemma` a verb candidate of `form` (after WordNet's own forms) and,
/// like a [`VERB_PARTS`] row, is exact for its pair and counts towards
/// blocking the regular `-ed` reading of `lemma`. `form` is never the lemma,
/// a WordNet form of it, or a spelling the suffix rules already lead back
/// to it; such a row belongs in [`VERB_PARTS`].
pub(crate) static VERB_EXTRA_FORMS: &[(&str, &str, VerbForms)] = &[
    // Sorted by byte order of the form, then the lemma.
    ("alit", "alight", PAST_AND_PARTICIPLE),
    ("anticked", "antic", PAST_AND_PARTICIPLE), // no rule leads -cked back to -c
    ("babysat", "babysit", PAST_AND_PARTICIPLE),
    ("bereft", "bereave", PAST_AND_PARTICIPLE),
    ("bode", "bide", PAST), // archaic past of bide (dwell); bode (portend) is its own verb
    ("bottlefed", "bottlefeed", PAST_AND_PARTICIPLE),
    ("breastfed", "breastfeed", PAST_AND_PARTICIPLE),
    ("cheerled", "cheerlead", PAST_AND_PARTICIPLE),
    ("chicken-fought", "chicken-fight", PAST_AND_PARTICIPLE),
    ("chickenfought", "chickenfight", PAST_AND_PARTICIPLE),
    ("counterstruck", "counterstrike", PAST_AND_PARTICIPLE),
    ("custom-made", "custom-make", PAST_AND_PARTICIPLE),
    ("daydreamt", "daydream", PAST_AND_PARTICIPLE),
    ("disproven", "disprove", PAST_PARTICIPLE),
    ("dogfought", "dogfight", PAST_AND_PARTICIPLE),
    ("film-made", "film-make", PAST_AND_PARTICIPLE),
    ("finedrawn", "finedraw", PAST_PARTICIPLE),
    ("finedrew", "finedraw", PAST),
    ("fistfought", "fistfight", PAST_AND_PARTICIPLE),
    ("flash-froze", "flash-freeze", PAST),
    ("flash-frozen", "flash-freeze", PAST_PARTICIPLE),
    ("foreswore", "foreswear", PAST),
    ("foresworn", "foreswear", PAST_PARTICIPLE),
    ("greenlit", "greenlight", PAST_AND_PARTICIPLE),
    ("hand-built", "hand-build", PAST_AND_PARTICIPLE),
    ("handbuilt", "handbuild", PAST_AND_PARTICIPLE),
    ("handwritten", "handwrite", PAST_PARTICIPLE),
    ("handwrote", "handwrite", PAST),
    ("housebroke", "housebreak", PAST),
    ("housebroken", "housebreak", PAST_PARTICIPLE),
    ("housekept", "housekeep", PAST_AND_PARTICIPLE),
    ("impulse-bought", "impulse-buy", PAST_AND_PARTICIPLE),
    ("joyridden", "joyride", PAST_PARTICIPLE),
    ("joyrode", "joyride", PAST),
    ("logged-in", "log-in", PAST_AND_PARTICIPLE),
    ("logs-in", "log-in", THIRD_PERSON_SINGULAR),
    ("matted-up", "matt-up", PAST_AND_PARTICIPLE),
    ("matts-up", "matt-up", THIRD_PERSON_SINGULAR),
    ("misdid", "misdo", PAST),
    ("misdone", "misdo", PAST_PARTICIPLE),
    ("misspoke", "misspeak", PAST),
    ("misspoken", "misspeak", PAST_PARTICIPLE),
    ("nosedove", "nosedive", PAST),
    ("overate", "overeat", PAST),
    ("overeaten", "overeat", PAST_PARTICIPLE),
    ("overfed", "overfeed", PAST_AND_PARTICIPLE),
    ("overleapt", "overleap", PAST_AND_PARTICIPLE),
    ("overthought", "overthink", PAST_AND_PARTICIPLE),
    ("prizefought", "prizefight", PAST_AND_PARTICIPLE),
    ("rebound", "rebind", PAST_AND_PARTICIPLE), // rebound (spring back) is its own verb and stays first
    ("regrew", "regrow", PAST),
    ("regrown", "regrow", PAST_PARTICIPLE),
    ("reshot", "reshoot", PAST_AND_PARTICIPLE),
    ("resold", "resell", PAST_AND_PARTICIPLE),
    ("sharpshot", "sharpshoot", PAST_AND_PARTICIPLE),
    ("shorn", "shear", PAST_PARTICIPLE),
    ("sight-sang", "sight-sing", PAST),
    ("sight-sung", "sight-sing", PAST_PARTICIPLE),
    ("sightsang", "sightsing", PAST),
    ("sightsung", "sightsing", PAST_PARTICIPLE),
    ("spoonfed", "spoonfeed", PAST_AND_PARTICIPLE),
    ("stock-taken", "stock-take", PAST_PARTICIPLE),
    ("stock-took", "stock-take", PAST),
    ("stricken", "strike", PAST_PARTICIPLE),
    ("sunburnt", "sunburn", PAST_AND_PARTICIPLE),
    ("tailor-made", "tailor-make", PAST_AND_PARTICIPLE),
    ("tarmacked", "tarmac", PAST_AND_PARTICIPLE), // no rule leads -cked back to -c
    ("trouble-shot", "trouble-shoot", PAST_AND_PARTICIPLE),
    ("troubleshot", "troubleshoot", PAST_AND_PARTICIPLE),
    ("undergrew", "undergrow", PAST),
    ("undergrown", "undergrow", PAST_PARTICIPLE),
    ("underran", "underrun", PAST),
    ("underspent", "underspend", PAST_AND_PARTICIPLE),
    ("unladen", "unlade", PAST_PARTICIPLE),
    ("unsaw", "unsee", PAST),
    ("unseen", "unsee", PAST_PARTICIPLE),
    ("unwove", "unweave", PAST),
    ("unwoven", "unweave", PAST_PARTICIPLE),
    ("whited-out", "white-out", PAST_AND_PARTICIPLE),
    ("whites-out", "white-out", THIRD_PERSON_SINGULAR),
    ("zincked", "zinc", PAST_AND_PARTICIPLE), // no rule leads -cked back to -c
];

/// `(lemma, past, participle)`: the canonical (American) past and past
/// participle of a verb whose [`VERB_PARTS`] and [`VERB_EXTRA_FORMS`] rows give
/// more than one form in the past or the participle slot, or whose regular
/// spelling is wrong although it has no past row (flambe, saute). Sorted by
/// lemma. The generator requires a row for every lemma with a contested slot,
/// and checks that each form is a row of its slot (or, with no past rows, a
/// rule spelling that differs from the regular past).
pub(crate) static PAST_CHOICE: &[(&str, &str, &str)] = &[
    ("abide", "abided", "abided"), // "abide by", "can't abide"; abode is the dwell sense (archaic), still listed
    ("address", "addressed", "addressed"),
    ("alight", "alighted", "alighted"),
    ("awake", "awoke", "awoken"),
    ("backslide", "backslid", "backslid"),
    ("be", "was", "been"),
    ("bear", "bore", "borne"),
    ("beat", "beat", "beaten"),
    ("beget", "begot", "begotten"),
    ("behold", "beheld", "beheld"),
    ("bereave", "bereaved", "bereaved"),
    ("beseech", "besought", "besought"),
    ("bespeak", "bespoke", "bespoken"),
    ("bestrew", "bestrewed", "bestrewed"),
    ("bestride", "bestrode", "bestridden"),
    ("bet", "bet", "bet"),
    ("bid", "bid", "bid"), // offer sense; bade/bidden are the command sense
    ("bide", "bided", "bided"), // bode is archaic
    ("bless", "blessed", "blessed"),
    ("broadcast", "broadcast", "broadcast"),
    ("burn", "burned", "burned"),
    ("bust", "busted", "busted"),
    ("bypass", "bypassed", "bypassed"),
    ("chide", "chided", "chided"),
    ("cleave", "cleaved", "cleaved"),
    ("clothe", "clothed", "clothed"),
    ("cost", "cost", "cost"),
    ("countersink", "countersank", "countersunk"),
    ("curse", "cursed", "cursed"),
    ("daydream", "daydreamed", "daydreamed"),
    ("disprove", "disproved", "disproved"),
    ("dive", "dived", "dived"),
    ("dream", "dreamed", "dreamed"),
    ("dwell", "dwelt", "dwelt"),
    ("fit", "fitted", "fitted"),
    ("flambe", "flambeed", "flambeed"), // no policy row; the rule would give flambed
    ("floodlight", "floodlit", "floodlit"),
    ("fly", "flew", "flown"),
    ("forbid", "forbade", "forbidden"),
    ("forecast", "forecast", "forecast"),
    ("foreshow", "foreshowed", "foreshown"),
    ("geld", "gelded", "gelded"),
    ("get", "got", "gotten"), // US participle
    ("gild", "gilded", "gilded"),
    ("gin", "ginned", "ginned"),
    ("gird", "girded", "girded"),
    ("gnaw", "gnawed", "gnawed"),
    ("grave", "graved", "graven"),
    ("greenlight", "greenlit", "greenlit"),
    ("grip", "gripped", "gripped"),
    ("hang", "hung", "hung"),
    ("heave", "heaved", "heaved"),
    ("hew", "hewed", "hewed"),
    ("indwell", "indwelt", "indwelt"),
    ("input", "inputted", "inputted"),
    ("inset", "inset", "inset"),
    ("interweave", "interwove", "interwoven"),
    ("inweave", "inweaved", "inwoven"),
    ("kneel", "knelt", "knelt"),
    ("knit", "knitted", "knitted"),
    ("lade", "laded", "laden"),
    ("lean", "leaned", "leaned"),
    ("leap", "leaped", "leaped"),
    ("learn", "learned", "learned"),
    ("lie", "lay", "lain"),  // recline/be located; lied is the fib sense
    ("light", "lit", "lit"), // lighted is the rarer form
    ("melt", "melted", "melted"),
    ("misspell", "misspelled", "misspelled"),
    ("mow", "mowed", "mowed"),
    ("nosedive", "nosedived", "nosedived"),
    ("outbid", "outbid", "outbid"),
    ("output", "outputted", "outputted"),
    ("outshine", "outshone", "outshone"),
    ("overbid", "overbid", "overbid"),
    ("overleap", "overleaped", "overleaped"),
    ("oversew", "oversewed", "oversewed"),
    ("pen", "penned", "penned"),
    ("plead", "pleaded", "pleaded"),
    ("podcast", "podcast", "podcast"),
    ("prove", "proved", "proved"),
    ("quit", "quit", "quit"),
    ("reave", "reaved", "reaved"),
    ("rebroadcast", "rebroadcast", "rebroadcast"),
    ("reeve", "rove", "rove"),
    ("resew", "resewed", "resewed"),
    ("rid", "rid", "rid"),
    ("ring", "rang", "rung"), // sound sense; ringed is encircle
    ("rive", "rived", "rived"),
    ("rough-hew", "rough-hewed", "rough-hewed"),
    ("saute", "sauteed", "sauteed"), // no policy row; the rule would give sauted
    ("saw", "sawed", "sawed"),
    ("sew", "sewed", "sewn"),
    ("shave", "shaved", "shaved"),
    ("shear", "sheared", "sheared"),
    ("shew", "shewed", "shewn"),
    ("shine", "shone", "shone"),
    ("shit", "shit", "shit"),
    ("shoe", "shod", "shod"),
    ("show", "showed", "shown"),
    ("shrink", "shrank", "shrunk"),
    ("shrive", "shrived", "shriven"),
    ("sink", "sank", "sunk"),
    ("ski", "skied", "skied"),
    ("skydive", "skydived", "skydived"),
    ("slay", "slew", "slain"),
    ("slide", "slid", "slid"),
    ("slink", "slunk", "slunk"),
    ("smell", "smelled", "smelled"),
    ("smite", "smote", "smitten"),
    ("sneak", "sneaked", "sneaked"),
    ("sow", "sowed", "sown"),
    ("speed", "sped", "sped"),
    ("spell", "spelled", "spelled"),
    ("spill", "spilled", "spilled"),
    ("spit", "spat", "spat"), // saliva sense; spitted is pierce
    ("spoil", "spoiled", "spoiled"),
    ("spotlight", "spotlighted", "spotlighted"),
    ("spring", "sprang", "sprung"),
    ("stave", "staved", "staved"),
    ("stink", "stank", "stunk"),
    ("strew", "strewed", "strewed"),
    ("strike", "struck", "struck"),
    ("strive", "strove", "striven"),
    ("sunburn", "sunburned", "sunburned"),
    ("sweat", "sweat", "sweat"),
    ("swell", "swelled", "swollen"),
    ("tear", "tore", "torn"), // rip sense; teared is cry
    ("telecast", "telecast", "telecast"),
    ("thrive", "thrived", "thrived"),
    ("transfix", "transfixed", "transfixed"),
    ("tread", "trod", "trodden"),
    ("unclothe", "unclothed", "unclothed"),
    ("undergird", "undergirded", "undergirded"),
    ("unlade", "unladed", "unladen"),
    ("unlearn", "unlearned", "unlearned"),
    ("unweave", "unwove", "unwoven"), // as weave
    ("upheave", "upheaved", "upheaved"),
    ("wake", "woke", "woken"),
    ("weave", "wove", "woven"),
    ("wed", "wedded", "wedded"),
    ("wet", "wet", "wet"),
    ("whipsaw", "whipsawed", "whipsawed"),
    ("wind", "wound", "wound"), // coil sense; winded is blow/scent
    ("work", "worked", "worked"),
];

/// Verbs whose American past doubles the final consonant where the WordNet
/// rows do not already say so. The generator validates each lemma and rejects
/// an entry the rows make redundant, or whose doubled past no rule leads back
/// to the lemma: a final `c` takes `k` ("zincked"), which the `-ed` rules do
/// not undo, so such a past goes in [`VERB_EXTRA_FORMS`] instead.
pub(crate) static PAST_DOUBLE: &[&str] = &[
    "air-drop",
    "air-ship",
    "anagram",
    "annul",
    "appal",
    "backlog",
    "backslap",
    "backstop",
    "bebop",
    "bed-hop",
    "bedhop",
    "besot",
    "bespot",
    "bib",
    "blacktop",
    "blog",
    "bobsled",
    "bog",
    "bootstrap",
    "brad",
    "bulldog",
    "cab",
    "cabal",
    "canal",
    "chit-chat",
    "co-occur",
    "comparison-shop",
    "compel",
    "control",
    "cooccur",
    "corral",
    "cross-refer",
    "decontrol",
    "defat",
    "defog",
    "dispel",
    "distil",
    "dogsled",
    "dry-rot",
    "egotrip",
    "enrol",
    "enthral",
    "excel",
    "expel",
    "extol",
    "flat-hat",
    "flim-flam",
    "fulfil",
    "gab",
    "gel",
    "gift-wrap",
    "globe-trot",
    "glug",
    "grok",
    "gut",
    "hap",
    "hop-skip",
    "hot-dog",
    "impel",
    "instal",
    "instil",
    "kit",
    "lollygag",
    "marcel",
    "mog",
    "namedrop",
    "one-step",
    "pal",
    "par",
    "parget",
    "patrol",
    "photoshop",
    "photostat",
    "propel",
    "rappel",
    "re-equip",
    "readmit",
    "reallot",
    "rebel",
    "regram",
    "rejig",
    "repel",
    "reship",
    "resubmit",
    "scab",
    "scam",
    "schlep",
    "screenshot",
    "she-bop",
    "shlep",
    "shrinkwrap",
    "side-slip",
    "sled",
    "slim",
    "snapchat",
    "spam",
    "spaz",
    "splat",
    "stag",
    "suntan",
    "surveil",
    "swan",
    "swob",
    "swop",
    "teargas",
    "thermostat",
    "thug",
    "tut",
    "two-step",
    "unclip",
    "unknot",
    "unstrap",
    "untag",
    "vlog",
    "whistlestop",
    "wiretap",
    "yip",
];

/// Verbs WordNet doubles (the British spelling) that American spelling writes
/// single: "benefited", "worshiped".
pub(crate) static PAST_SINGLE: &[&str] = &[
    "arc", "bayonet", "benefit", "bias", "combat", "hiccup", "ricochet", "tittup", "worship",
];

/// Verbs with no past form; the past is kept unchanged.
pub(crate) static PAST_DEFECTIVE: &[&str] = &["beware"];

/// `(form, lemma)`: WordNet `-ed` verb rows of a lemma with no past rows that
/// are neither the canonical past nor its British doubling: spelling
/// variants the runtime never gives as the past, only after it in the
/// `*_forms` lists. Sorted by `(form, lemma)`. The
/// generator audits it, so a new WordNet release cannot add such a row
/// unnoticed.
pub(crate) static PAST_VARIANTS: &[(&str, &str)] = &[
    ("chevied", "chivy"),
    ("chivvied", "chivy"),
    ("co-ordinated", "coordinate"),
    ("honied", "honey"),
    ("swopped", "swap"),
    ("trameled", "trammel"),
    ("tramelled", "trammel"),
];
