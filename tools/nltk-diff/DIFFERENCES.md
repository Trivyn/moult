# NLTK differential

Dev-only comparison of moult's `singularize` against NLTK's
`WordNetLemmatizer().lemmatize(w, "n")` on Princeton WordNet 3.0. It exists to
find moult bugs, not to match NLTK: NLTK's lemmatizer applies detachment rules and
returns the shortest candidate that is in WordNet, with no policy.

## How to run

From the repository root (the first run downloads WordNet 3.0 into the
git-ignored `tools/nltk-diff/.cache/`):

    uv run --with nltk==3.9.2 python -I tools/nltk-diff/diff.py            # rewrite expected.tsv, expected-guess.tsv, expected-lemma.tsv and this file
    uv run --with nltk==3.9.2 python -I tools/nltk-diff/diff.py --guess    # rewrite only expected-guess.tsv
    uv run --with nltk==3.9.2 python -I tools/nltk-diff/diff.py --check    # fail if any of the three expected files would change
    uv run --with nltk==3.9.2 python -I tools/nltk-diff/diff.py --guess --check
    uv run --with nltk==3.9.2 python -I tools/nltk-diff/diff.py --lemma    # rewrite only expected-lemma.tsv (verbs and adjectives)
    uv run --with nltk==3.9.2 python -I tools/nltk-diff/diff.py --lemma --check

moult is called through `cargo xtask-inflect` (words on stdin, TSV on stdout),
and with `--guess` for the opt-in mode. `expected.tsv` is the default mode, the
guarantee: `singularize` never guesses. `expected-guess.tsv` is
`Inflector::builder().guess_unknown(true)`, so the opt-in residual is
reproducible and reviewable.
Only lower-case words are compared. Each disagreement lands in exactly one
bucket; the rules apply in the order the buckets are listed below
(`bucket()` in `diff.py`). `expected.tsv` holds every disagreement as
`word, moult, nltk, bucket`; a change in moult behaviour shows up as a diff
there. The buckets below are described once, under the default mode; the opt-in
section lists the same buckets plus the `fallback-*` ones.

## Word list

| source | words |
|---|---|
| src/nouns.txt | 44552 |
| moult plural of each noun (unique) | 43975 |
| FORM_TO_LEMMA forms | 1355 |
| /usr/share/dict/words, lower-cased (sha256 `be41ad97963bf8dabedd5871d5d691596175269d540956b0f9965a885c2bbab9`) | 234456 |
| union | 287345 |
| union, lower-case words compared | 287345 |

The committed expected.tsv and expected-guess.tsv were produced on macOS's `/usr/share/dict/words` (sha256 `be41ad97963bf8dabedd5871d5d691596175269d540956b0f9965a885c2bbab9`). `--check` refuses, with a message, when that file is absent or its hash differs, rather than comparing a different word set.

## Result: default mode

The default mode is the guarantee: `singularize` never guesses, so a word that no dictionary-checked step resolves is unchanged. The `fallback-*` buckets can then hold only rows where NLTK moves a word moult leaves alone.

NLTK 3.9.2, WordNet 3.0. Agreement: 285325 / 287345 = 99.30%. Disagreements: 2020.

| bucket | count |
|---|---|
| invariant | 38 |
| policy-choice | 103 |
| irregular-form | 33 |
| names | 22 |
| extra-rule | 582 |
| min-stem | 91 |
| data-version | 1036 |
| nltk-shortest-candidate | 8 |
| nltk-exception-only | 22 |
| fallback-other | 61 |
| nltk-morphy-quirk | 22 |
| different-lemma | 2 |

#### invariant (38)

The word is on moult's closed INVARIANT list (zero plurals, mass nouns, fields of study in -ics). Policy is to leave it alone; NLTK strips the final s whenever the result is in WordNet.

| word | moult | nltk |
|---|---|---|
| bellows | bellows | bellow |
| jeans | jeans | jean |
| pliers | pliers | plier |
| pragmatics | pragmatics | pragmatic |
| propaedeutics | propaedeutics | propaedeutic |
| shambles | shambles | shamble |
| shorts | shorts | short |
| species | species | specie |
| statics | statics | static |
| thrips | thrips | thrip |

#### policy-choice (103)

A word with more than one reading where the crate states a policy: SINGULAR_CHOICE ("leaves" -> "leaf", "cookies" -> "cookie"), MAN_REGULAR nouns ("human" is not a -man plural), and the checked -men/-man and -ses/-sis rules NLTK does not have. NLTK has no such choice and takes the shortest candidate.

| word | moult | nltk |
|---|---|---|
| bogies | bogie | bogy |
| caddies | caddie | caddy |
| corrigenda | corrigendum | corrigenda |
| entozoa | entozoon | entozoan |
| epizoa | epizoon | epizoan |
| halteres | haltere | halter |
| mycobacteria | mycobacterium | mycobacteria |
| oesophagi | oesophagus | esophagus |
| ploughmen | ploughman | plowman |
| stymies | stymie | stymy |

#### irregular-form (33)

A Latin/Greek or other irregular plural that OEWN lists as a form of a lemma (or the IRREGULAR supplement: person/people, bacterium/bacteria); NLTK's exception list lacks the pair and returns the word unchanged.

| word | moult | nltk |
|---|---|---|
| anthozoa | anthozoan | anthozoa |
| bacteria | bacterium | bacteria |
| hymenia | hymenium | hymenia |
| hymenoptera | hymenopteran | hymenoptera |
| lepidoptera | lepidopteran | lepidoptera |
| lumbi | lumbus | lumbi |
| magi | magus | magi |
| parazoa | parazoan | parazoa |
| people | person | people |
| tyros | tyro | tiro |

#### names (22)

Words in moult's names list that are not common nouns. moult treats them as already singular names; NLTK has no name list and may strip a final s.

| word | moult | nltk |
|---|---|---|
| as | as | a |
| briss | briss | bris |
| cheremiss | cheremiss | cheremis |
| es | es | e |
| hasidim | hasidim | hasid |
| hollands | hollands | holland |
| mls | mls | ml |
| mrs | mrs | mr |
| pekingese | pekingese | pekinese |
| scots | scots | scot |

#### extra-rule (582)

The checked -men -> -man and -ses -> -sis rules ("businessmen", "fibroses"); NLTK has a -men rule only through its exception list and no -ses -> -sis rule.

| word | moult | nltk |
|---|---|---|
| abiogeneses | abiogenesis | abiogeneses |
| adiposes | adiposis | adiposes |
| apophases | apophasis | apophases |
| bilharziases | bilharziasis | bilharziases |
| headwomen | headwoman | headwomen |
| linewomen | linewoman | linewomen |
| lobsterwomen | lobsterwoman | lobsterwomen |
| osmoses | osmosis | osmoses |
| sideswomen | sideswoman | sideswomen |
| uranalyses | uranalysis | uranalyses |

#### min-stem (91)

moult refuses a rule output shorter than three characters ("as" is not the plural of "a"); NLTK has no such floor.

| word | moult | nltk |
|---|---|---|
| bbs | bbs | bb |
| bms | bms | bm |
| dgs | dgs | dg |
| ens | ens | en |
| exes | exes | ex |
| ges | ges | ge |
| mgs | mgs | mg |
| pas | pas | pa |
| pus | pus | pu |
| yrs | yrs | yr |

#### data-version (1036)

(Compared against common lower-case lemmas only; capitalised PWN lemmas are tracked separately.) One side's answer exists only in one dictionary: Open English WordNet 2026 (moult) versus Princeton WordNet 3.0 (NLTK). Neither is wrong; the dictionaries differ.

| word | moult | nltk |
|---|---|---|
| concertinists | concertinist | concertinists |
| deoxycytidylates | deoxycytidylate | deoxycytidylates |
| e-consultings | e-consulting | e-consultings |
| hole-in-ones | hole-in-one | hole-in-ones |
| misleadingnesses | misleadingness | misleadingnesses |
| monoideisms | monoideism | monoideisms |
| napoleonianas | napoleoniana | napoleonianas |
| ombudspersons | ombudsperson | ombudspersons |
| parabolographs | parabolograph | parabolographs |
| watertightnesses | watertightness | watertightnesses |

#### nltk-shortest-candidate (8)

The word is a noun and moult keeps it, but its stripped form is also a noun and NLTK's lemmatize() returns the shortest candidate. moult only strips through checked rules after the curated lists; keeping a known word is the conservative result.

| word | moult | nltk |
|---|---|---|
| buss | buss | bus |
| camass | camass | camas |
| canvass | canvass | canvas |
| coss | coss | cos |
| crying | crying | cry |
| cutlass | cutlass | cutlas |
| pass | pass | pas |
| puss | puss | pus |

#### nltk-exception-only (22)

NLTK reaches a PWN noun through its exception list (or a detachment chain) that moult's dictionary and rules do not; moult leaves the unknown word unchanged, the conservative result.

| word | moult | nltk |
|---|---|---|
| andtheridia | andtheridia | antheridium |
| araglis | araglis | argali |
| diaerses | diaerses | diaeresis |
| diathses | diathses | diathesis |
| filariiae | filariiae | filaria |
| gembucks | gembucks | gemsbuck |
| kumiss | kumiss | kumis |
| pess | pess | pes |
| siss | siss | sis |
| therses | therses | thyrse |

#### fallback-other (61)

Remaining disagreements on words moult's dictionary does not settle: moult keeps the word (or, in the opt-in mode, lightly strips it), NLTK answers with a PWN name or an exception-list lemma.

| word | moult | nltk |
|---|---|---|
| ashkenazim | ashkenazim | ashkenazi |
| baris | baris | bari |
| bolsheviki | bolsheviki | bolshevik |
| broadways | broadways | broadway |
| mithras | mithras | mithra |
| ranunculi | ranunculi | ranunculus |
| reguli | reguli | regulus |
| tates | tates | tate |
| thraces | thraces | thrace |
| utas | utas | uta |

#### nltk-morphy-quirk (22)

NLTK's output is not a WordNet noun or is an artefact of its detachment rules and exception lists (it returns the word's own entry when no candidate hits). moult only outputs dictionary-checked nouns.

| word | moult | nltk |
|---|---|---|
| fess | fess | fes |
| graves | grave | graf |
| grazes | graze | graz |
| ingress | ingress | ingres |
| judas | judas | juda |
| mons | mons | mon |
| mores | mores | more |
| plexiglass | plexiglass | plexiglas |
| raves | rave | raf |
| teras | teras | tera |

#### different-lemma (2)

Both outputs are WordNet nouns but different ones; the word has more than one plausible reduction and moult's order of rules differs from morphy's shortest-candidate choice.

| word | moult | nltk |
|---|---|---|
| cryings | crying | cry |
| touracos | touraco | turaco |

#### bug (0)

Unexplained residue: every row, none judged intentional. The ordered rules are broad, so an empty bucket does not mean every row is right.

| word | moult | nltk |
|---|---|---|

## Result: opt-in `guess_unknown(true)`

The same comparison with the unknown-word fallback on (`cargo xtask-inflect --guess`; rows in `expected-guess.tsv`). Every row that differs from the default mode is a word the fallback changed. These are best-effort guesses for words WordNet lacks, and the suspected defects below are the known residual of the opt-in.

NLTK 3.9.2, WordNet 3.0. Agreement: 284967 / 287345 = 99.17%. Disagreements: 2378.

| bucket | count |
|---|---|
| invariant | 38 |
| policy-choice | 103 |
| irregular-form | 33 |
| names | 22 |
| extra-rule | 582 |
| min-stem | 89 |
| data-version | 1036 |
| nltk-shortest-candidate | 8 |
| fallback-ies | 2 |
| fallback-es | 4 |
| fallback-s-after-e | 208 |
| fallback-s | 150 |
| nltk-exception-only | 21 |
| fallback-other | 58 |
| nltk-morphy-quirk | 22 |
| different-lemma | 2 |

#### invariant (38)

| word | moult | nltk |
|---|---|---|
| bellows | bellows | bellow |
| jeans | jeans | jean |
| pliers | pliers | plier |
| pragmatics | pragmatics | pragmatic |
| propaedeutics | propaedeutics | propaedeutic |
| shambles | shambles | shamble |
| shorts | shorts | short |
| species | species | specie |
| statics | statics | static |
| thrips | thrips | thrip |

#### policy-choice (103)

| word | moult | nltk |
|---|---|---|
| bogies | bogie | bogy |
| caddies | caddie | caddy |
| corrigenda | corrigendum | corrigenda |
| entozoa | entozoon | entozoan |
| epizoa | epizoon | epizoan |
| halteres | haltere | halter |
| mycobacteria | mycobacterium | mycobacteria |
| oesophagi | oesophagus | esophagus |
| ploughmen | ploughman | plowman |
| stymies | stymie | stymy |

#### irregular-form (33)

| word | moult | nltk |
|---|---|---|
| anthozoa | anthozoan | anthozoa |
| bacteria | bacterium | bacteria |
| hymenia | hymenium | hymenia |
| hymenoptera | hymenopteran | hymenoptera |
| lepidoptera | lepidopteran | lepidoptera |
| lumbi | lumbus | lumbi |
| magi | magus | magi |
| parazoa | parazoan | parazoa |
| people | person | people |
| tyros | tyro | tiro |

#### names (22)

| word | moult | nltk |
|---|---|---|
| as | as | a |
| briss | briss | bris |
| cheremiss | cheremiss | cheremis |
| es | es | e |
| hasidim | hasidim | hasid |
| hollands | hollands | holland |
| mls | mls | ml |
| mrs | mrs | mr |
| pekingese | pekingese | pekinese |
| scots | scots | scot |

#### extra-rule (582)

| word | moult | nltk |
|---|---|---|
| abiogeneses | abiogenesis | abiogeneses |
| adiposes | adiposis | adiposes |
| apophases | apophasis | apophases |
| bilharziases | bilharziasis | bilharziases |
| headwomen | headwoman | headwomen |
| linewomen | linewoman | linewomen |
| lobsterwomen | lobsterwoman | lobsterwomen |
| osmoses | osmosis | osmoses |
| sideswomen | sideswoman | sideswomen |
| uranalyses | uranalysis | uranalyses |

#### min-stem (89)

| word | moult | nltk |
|---|---|---|
| bbs | bbs | bb |
| bis | bis | bi |
| bms | bms | bm |
| dgs | dgs | dg |
| ens | ens | en |
| fts | fts | ft |
| gms | gms | gm |
| mms | mms | mm |
| pis | pis | pi |
| rus | rus | ru |

#### data-version (1036)

| word | moult | nltk |
|---|---|---|
| deoxycytidylates | deoxycytidylate | deoxycytidylates |
| e-consultings | e-consulting | e-consultings |
| hole-in-ones | hole-in-one | hole-in-ones |
| misleadingnesses | misleadingness | misleadingnesses |
| monoideisms | monoideism | monoideisms |
| napoleonianas | napoleoniana | napoleonianas |
| ombudspersons | ombudsperson | ombudspersons |
| parabolographs | parabolograph | parabolographs |
| syllogistics | syllogistic | syllogistics |
| watertightnesses | watertightness | watertightnesses |

#### nltk-shortest-candidate (8)

| word | moult | nltk |
|---|---|---|
| buss | buss | bus |
| camass | camass | camas |
| canvass | canvass | canvas |
| coss | coss | cos |
| crying | crying | cry |
| cutlass | cutlass | cutlas |
| pass | pass | pas |
| puss | puss | pus |

#### fallback-ies (2)

| word | moult | nltk |
|---|---|---|
| outboundaries | outboundary | outboundaries |
| sherryvallies | sherryvally | sherryvallies |

#### fallback-es (4)

| word | moult | nltk |
|---|---|---|
| autocomplexes | autocomplex | autocomplexes |
| carritches | carritch | carritches |
| gamashes | gamash | gamashes |
| gramashes | gramash | gramashes |

#### fallback-s-after-e (208)

| word | moult | nltk |
|---|---|---|
| aftertimes | aftertime | aftertimes |
| ascones | ascone | ascones |
| bettergates | bettergate | bettergates |
| brevirostrines | brevirostrine | brevirostrines |
| impages | impage | impages |
| otherwhiles | otherwhile | otherwhiles |
| scansores | scansore | scansores |
| scarpines | scarpine | scarpines |
| sequestratrices | sequestratrice | sequestratrices |
| sycones | sycone | sycones |

#### fallback-s (150)

| word | moult | nltk |
|---|---|---|
| grovelings | groveling | grovelings |
| hinderlands | hinderland | hinderlands |
| lipperings | lippering | lipperings |
| pachons | pachon | pachons |
| sexagesimals | sexagesimal | sexagesimals |
| skewings | skewing | skewings |
| tapeats | tapeat | tapeats |
| tiddledywinks | tiddledywink | tiddledywinks |
| tileworks | tilework | tileworks |
| yellowshanks | yellowshank | yellowshanks |

#### nltk-exception-only (21)

| word | moult | nltk |
|---|---|---|
| alas | alas | ala |
| araglis | araglis | argali |
| bicennaries | bicennaries | bicentenary |
| cercariiae | cercariiae | cercaria |
| diathses | diathses | diathesis |
| glochidcia | glochidcia | glochidium |
| kumiss | kumiss | kumis |
| rhachises | rhachises | rachis |
| stotkini | stotkini | stotinka |
| succuss | succuss | succus |

#### fallback-other (58)

| word | moult | nltk |
|---|---|---|
| ates | ates | ate |
| blackfeet | blackfeet | blackfoot |
| bolsheviki | bolsheviki | bolshevik |
| cebus | cebus | cebu |
| diss | diss | dis |
| gembucks | gembuck | gemsbuck |
| germen | germen | german |
| ibo | ibo | igbo |
| semitics | semitics | semitic |
| soss | soss | sos |

#### nltk-morphy-quirk (22)

| word | moult | nltk |
|---|---|---|
| arses | arse | arses |
| boss | boss | bos |
| doses | dose | dos |
| eases | ease | eas |
| fess | fess | fes |
| grazes | graze | graz |
| levis | levis | levi |
| raves | rave | raf |
| ruses | ruse | rus |
| sass | sass | sas |

#### different-lemma (2)

| word | moult | nltk |
|---|---|---|
| cryings | crying | cry |
| touracos | touraco | turaco |

#### bug (0)

Unexplained residue: every row, none judged intentional. The ordered rules are broad, so an empty bucket does not mean every row is right.

| word | moult | nltk |
|---|---|---|

## Suspected defects in the opt-in fallback (known residual)

These apply only with `guess_unknown(true)`; the default mode never guesses, so
none of them can occur there (the default-mode `fallback-*` buckets for the
unchecked rules are empty). Rows where the opt-in fallback produces a string that
is not an OEWN noun are bucketed as `fallback-*`, because the opt-in is
documented policy.

The tightened fallback (it now refuses `-as -is -us -ss -os -ys -ics -ities -wards
-selves -ops`, a vowel + `-ses`, `-sses`, `-etes`, the taxon endings `-ales -iformes
-ides`, "facies", and compounds of an invariant noun) removed 1280 rows from the
previous run (49 + 28 + 1512 + 927 before; 30 + 14 + 727 + 465 now in the four
fallback buckets). Fixed, and no longer listed:

- `-ics`, `-ops`, `-wards` words ("backwards", "afterwards", "echinops").
- `-os` and `-ys` Greek singulars and genus names ("tholos", "xyrichthys").
- `-ales`, `-iformes`, `-ides` orders and taxa ("agaricales").
- `-ities` mass nouns ("calvities", "nigrities"), "facies" and compounds of
  "species" and "series" ("superspecies", "subseries").
- Names in `-ses` and `-sses` ("moses", "ulysses", "rameses"), and `-etes` ("kubernetes").

Cost of the tightening: about 1280 unknown words that NLTK also leaves alone are
now left alone by moult too. Reading the removed rows, nearly all were non-plurals
(taxa, Greek and Latin singulars, adverbs); the genuine regular plurals now
unchanged are a handful of compounds such as "blooddrops", "beechdrops" and
"pinedrops". The 8 new rows (a word NLTK maps to a name or a PWN noun, moult now
keeps) are "broadways", "demotics", "galways", "germanics", "saccos", "semitics",
"thos" and "oses".

The known-head check (a fallback reduction is accepted only when the shortened
word ends in an OEWN noun of at least three letters, the whole word or a proper
suffix) then removed a further 634 rows from the four fallback buckets (30 + 14 +
727 + 465 before; 4 + 5 + 318 + 275 now) and fixed the non-words that were listed
here: "abies" -> "aby", "colluvies", "balbuties", "hirsuties", "antirabies",
"consocies", "macies" (the Latin `-ies` singulars); "lichenes", "gekkones",
"ascolichenes", "clavicornes", "dicotyledones" (Latin `-es` plurals);
"laches" -> "lach", "natchitoches", "albanenses". Nine rows moved into
`nltk-exception-only` and `fallback-other` (moult now leaves a word unchanged
that NLTK reduces).

The head check was then tightened again: a reduction is accepted only when the
whole result is an OEWN noun, or a proper suffix of at least four letters is a
noun with at least two letters before it (a plausible compound boundary). This
removed the short-head false positives ("elaps" -> "elap" via "lap", "perhaps"
-> "perhap" via "hap") and moved the four fallback buckets from 4 + 5 + 313 +
269 to 2 + 4 + 208 + 150 rows.

Still suspected, and not fixed (the opt-in is best-effort for words WordNet lacks):

- A compound whose last part is a noun reduces to a non-word: "afterhours" ->
  "afterhour", "belowstairs" -> "belowstair". The default mode leaves both alone
  (`tests/cases.rs`); the opt-in output is pinned as a known limitation in
  `tests/guess.rs`.
- The head check is weak where a longer noun happens to end the word: the
  reduction keeps a non-word whose last four or more letters are a noun
  ("alabastrites" -> "alabastrite" via "rite"), so `fallback-s-after-e` can
  still hold a Latin plural or a mineral name whose reduction ends in a
  four-letter noun. A sample of 45 of the 422 remaining fallback rows shows
  about a dozen non-words of that shape ("aerogene", "raptore", "traditore",
  "carnifice", "perates", "helode", "impenne", "johnadream", "chanking").
- A handful of `-ies` words ("andries" -> "andry", "manyplies" -> "manyply",
  "outboundaries", "sherryvallies") and `-ches` / `-shes` compounds
  ("carritches", "gamashes") reduce to a string that is not a noun but ends
  in one.
- `min-stem` blocks reductions to real two-letter nouns ("ads", "ids", "pis")
  because of the 3-letter floor: a deliberate cost of the floor.

## Lemma mode (`--lemma`)

moult's `lemmatize(w, Verb)` and `lemmatize(w, Adjective)` (`cargo xtask-inflect --lemma`) against `WordNetLemmatizer().lemmatize(w, "v")` and `(w, "a")`. NLTK returns the shortest of morphy's lemmas, or the word when it finds none. Each word is compared once per part of speech; a disagreement is one row of `expected-lemma.tsv` (`word, pos, moult, nltk, bucket`, `v` or `a`). Adverbs are not compared: NLTK's morphy has no adverb rules. The nouns are `singularize` and are covered above.

| source | words |
|---|---|
| src/verbs.txt | 8734 |
| src/adjectives.txt | 20324 |
| VERB_FORMS forms | 1863 |
| ADJECTIVE_FORMS forms | 1190 |
| naive inflections of each verb lemma (-s/-es, -ed, -ing) | 35084 |
| naive inflections of each adjective lemma (-er, -est) | 50676 |
| /usr/share/dict/words, lower-cased | 234456 |
| union, lower-case words compared | 322357 |

The naive inflections add the regular -s/-es, -ed, -ing (and -er, -est) forms of every lemma, dropping a final e, changing y to i, and doubling the final consonant of a one-syllable consonant-vowel-consonant stem. Many are non-words; they probe rule behaviour, not usage. The word list includes `/usr/share/dict/words` (sha256 `be41ad97963bf8dabedd5871d5d691596175269d540956b0f9965a885c2bbab9`), recorded in `expected-lemma.tsv` as for the noun modes.

Agreement: 641341 / 644714 = 99.48% of word and part-of-speech pairs. Disagreements: 3373 (verbs 673, adjectives 2700).

| bucket | verbs | adjectives | total |
|---|---|---|---|
| capitalised | 3 | 9 | 12 |
| curated | 28 | 4 | 32 |
| data-version | 243 | 279 | 522 |
| order | 237 | 46 | 283 |
| min-stem | 0 | 268 | 268 |
| nltk-exception | 9 | 111 | 120 |
| extra-rule | 136 | 1983 | 2119 |
| extra-form | 17 | 0 | 17 |
| bug | 0 | 0 | 0 |

The rules apply in this order (`bucket()` in `lemma_diff`): capitalised, curated, data-version, order, min-stem, nltk-exception, extra-rule, extra-form; the first match wins and `bug` is the residue.

#### capitalised (12)

One of the word, moult's answer or NLTK's answer is a lemma written only with capitals ("french", "irish", "romance" as a name). moult knows such a lemma and lists it for itself, but no suffix rule ever reaches it; NLTK lower-cases its index and strips freely.

| word | pos | moult | nltk |
|---|---|---|---|
| dutcher | a | dutcher | dutch |
| frenched | v | frenched | french |
| frenching | v | frenching | french |
| germaner | a | germane | german |
| germanest | a | germane | german |
| gied | v | gied | gi |
| hollywooder | a | hollywooder | hollywood |
| irisher | a | irisher | irish |
| romancer | a | romancer | romance |
| scottisher | a | scottisher | scottish |

#### curated (32)

The form is in LEMMA_CHOICE (src/policy.rs): a form with more than one reading where the crate states the answer ("appalled" -> "appall", "fell" -> "fall", "outer" -> "outer", "best" -> "good"). NLTK has no such choice and takes the shortest candidate or its exception list.

| word | pos | moult | nltk |
|---|---|---|---|
| best | a | good | best |
| bore | v | bear | bore |
| caddies | v | caddie | caddy |
| caddying | v | caddie | caddy |
| enrolling | v | enroll | enrol |
| feed | v | feed | fee |
| fell | v | fall | fell |
| fulfilled | v | fulfill | fulfil |
| lesser | a | lesser | less |
| slew | v | slay | slew |

#### data-version (522)

The word or an answer is a lemma in only one dictionary: Open English WordNet 2026 (moult) versus Princeton WordNet 3.0 (NLTK). Mostly rule results on words only OEWN has ("twerk", "favorite"), or the reverse. Neither is wrong; the dictionaries differ.

| word | pos | moult | nltk |
|---|---|---|---|
| cringeyer | a | cringey | cringeyer |
| dual-purposest | a | dual-purpose | dual-purposest |
| dual-useest | a | dual-use | dual-useest |
| favorited | v | favorite | favorited |
| pro-rapeer | a | pro-rape | pro-rapeer |
| pshaws | v | pshaw | pshaws |
| re-electing | v | re-elect | re-electing |
| retaliativeer | a | retaliative | retaliativeer |
| transphobicer | a | transphobic | transphobicer |
| upcycled | v | upcycle | upcycled |

#### order (283)

Both answers are lemmas of the word (moult lists NLTK's among its candidates, or both are PWN lemmas and NLTK's is shorter). NLTK returns the shortest of morphy's lemmas ("hating" -> "hat"); moult follows its stated order, the -e restoring rule before the bare stem ("hating" -> "hate"), and a word that is itself a lemma before a shorter stem ("canvass").

| word | pos | moult | nltk |
|---|---|---|---|
| axing | v | axe | ax |
| caned | v | cane | can |
| cones | v | cone | con |
| jibed | v | jibe | jib |
| modernest | a | moderne | modern |
| sniping | v | snipe | snip |
| stymied | v | stymy | stymie |
| urbaner | a | urbane | urban |
| wined | v | wine | win |
| wining | v | wine | win |

#### min-stem (268)

NLTK reaches a lemma of one or two characters through a rule ("98est" -> "98", "cest" -> "c"); moult's adjective rules never emit fewer than three characters. These are spurious readings of non-words.

| word | pos | moult | nltk |
|---|---|---|---|
| 0er | a | 0er | 0 |
| 24er | a | 24er | 24 |
| 52est | a | 52est | 52 |
| 5est | a | 5est | 5 |
| 64er | a | 64er | 64 |
| 65er | a | 65er | 65 |
| 84er | a | 84er | 84 |
| 86er | a | 86er | 86 |
| cder | a | cder | cd |
| upest | a | upest | up |

#### nltk-exception (120)

The word is on NLTK's exception list for that part of speech (many adjectives map to themselves, e.g. "archer"), which stops morphy applying its rules, while moult's rules find a lemma of at least three characters ("co-opted" -> "co-opt", "archer" -> "arch"). The exception-list entry is the evidence; a shorter answer is not accepted here and lands in bug. The differences are in moult's favour in the sense that the stem is a lemma of the part of speech.

| word | pos | moult | nltk |
|---|---|---|---|
| bounder | a | bound | bounder |
| buster | a | bust | buster |
| cracker | a | crack | cracker |
| leer | a | lee | leer |
| multiplexer | a | multiplex | multiplexer |
| oliver | a | olive | oliver |
| owner | a | own | owner |
| spreader | a | spread | spreader |
| teenager | a | teenage | teenager |
| wholesaler | a | wholesale | wholesaler |

#### extra-rule (2119)

moult's rules that morphy lacks find a lemma and NLTK finds none: -ied ("autopsied" -> "autopsy"), -ying ("retying" -> "retie"), a doubled final consonant ("stopped" -> "stop", "bigger" -> "big"), and -ier / -iest for adjectives ("happier" -> "happy"). Most rows are adjectives because the word list holds the naive -ier / -iest of every -y adjective, many of them non-words ("accessarier"): the rule is checked against the dictionary, the generator is not.

| word | pos | moult | nltk |
|---|---|---|---|
| compulsorier | a | compulsory | compulsorier |
| cruddiest | a | cruddy | cruddiest |
| dextrorotariest | a | dextrorotary | dextrorotariest |
| hying | v | hie | hying |
| outdoorsiest | a | outdoorsy | outdoorsiest |
| palpatorier | a | palpatory | palpatorier |
| persnicketier | a | persnickety | persnicketier |
| refractorier | a | refractory | refractorier |
| too-greediest | a | too-greedy | too-greediest |
| user-friendlier | a | user-friendly | user-friendlier |

#### extra-form (17)

The word is in VERB_EXTRA_FORMS (src/policy.rs) as a form of moult's answer: a policy-listed verb form that neither WordNet's form list nor the suffix rules reach ("alit" -> "alight", "shorn" -> "shear", "custom-made" -> "custom-make"). NLTK has no such list and keeps the word.

| word | pos | moult | nltk |
|---|---|---|---|
| alit | v | alight | alit |
| custom-made | v | custom-make | custom-made |
| disproven | v | disprove | disproven |
| flash-frozen | v | flash-freeze | flash-frozen |
| overfed | v | overfeed | overfed |
| shorn | v | shear | shorn |
| stricken | v | strike | stricken |
| sunburnt | v | sunburn | sunburnt |
| tailor-made | v | tailor-make | tailor-made |
| unwoven | v | unweave | unwoven |

#### bug (0)

Unexplained residue: every row, none judged intentional.

| word | pos | moult | nltk |
|---|---|---|---|
