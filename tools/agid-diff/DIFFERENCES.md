# AGID differential

Dev-only, not shipped, not run in CI. It compares moult's verb readings, and then
its generated past tense and past participle (last section), with the
past and past participle forms of the Automatically Generated Inflection
Database (AGID 2016.01.19, Kevin Atkinson), for every lower-case WordNet verb lemma AGID
covers. Run from the repository root (Python 3 standard library only):

```sh
python3 -I tools/agid-diff/diff.py          # rewrite expected-verb.tsv, expected-past.tsv and DIFFERENCES.md
python3 -I tools/agid-diff/diff.py --check  # fail if any would change, or a judged row has no reason
```

The script reads `.cache/agid-2016.01.19.tar.gz` (git-ignored; downloaded from
https://downloads.sourceforge.net/wordlist/agid-2016.01.19.tar.gz only when absent) and refuses any file whose SHA-256 is not
`15d2d792d309d2dc838bf75d8abcd3feb36708c219dc5158d4fff70b89e601d1`. Only `infl.txt` and `README` are read, by exact member name, as
latin-1 text and never executed. moult's side comes from
`cargo xtask-inflect --verb-readings`. `expected-verb.tsv` has the columns
`form`, `lemma`, `moult`, `agid`, `bucket`, sorted; `moult` and `agid` list the
slots `past` and `pastpart` (`-` for none); `agid` marks a slot where the
form is only a variant as `past(v)`. The TSV changes whenever moult's verb
tables do, which is the point: it shows what a policy change did.

## What is compared

- Universe: the lower-case WordNet verb lemmas in `src/verbs.txt` that have an AGID
  `V` or `V?` entry (8276 lemmas).
- Forms fed to moult (17947): every past and past participle AGID lists for those
  lemmas, every WordNet verb form of them (`VERB_FORMS` in `src/data.rs`),
  every form named by a `VERB_PARTS` or `VERB_EXTRA_FORMS` row in
  `src/policy.rs`, and one regular -ed probe (`+ed`, `+d` after `e`, `y` to
  `ied`; "buyed", "falled", "arised") for each lemma whose AGID past or
  participle includes a form that is not a regular -ed spelling. The probe
  measures blocking: a policy past row must stop the `-ed` rule from reading it.
  It does not double a final consonant, so an irregular lemma with no past row
  whose regular past doubles ("refit", "refitted") reads the probe "refited";
  those rows go to `known-limitation`. A pair is compared only when the form is a candidate of one of these, so a
  moult reading of a form nobody fed it is not seen.
- Slots: only `Past` and `PastParticiple` (this also covers a zero-change
  verb: "cut" is its own past and participle). Base, present, `-ing` and `-s`
  forms are rule-generated and out of scope.
- AGID's line is `past | [past participle |] -ing | -s`; with three groups the
  participle equals the past. `be`, `wit`, `may`, `shall` and `methinks` have
  their own layouts (README, "Special cases"): `be` takes groups 1 and 2 as pasts
  and 3 as participle; `wit` takes its first group as both; `may`, `shall` and
  `methinks` take their first group as past only.
- **Inclusion policy.** An AGID entry is *standard* when it carries none of the
  tags `~`, `!`, `?` and its variant level is at most 1 (no level means 0).
  Everything else is *variant*: tagged entries (a slight chance, or likely a
  form of another word, or not in AGID's word list), and level 1.1, 2 and
  above (archaic, hardly used, or merely possible). So "learnt" (level 1) and
  "dove" (level 1) are standard; "wast" (level 2) is variant. A form that is
  standard in one slot and variant in the other counts as standard in the
  first only. The `<` tag (a good chance) does not demote an entry.
- The expectation: moult has every standard entry and may omit a variant; it
  does not read a form in a slot AGID does not list for the lemma at all, but
  may read one AGID lists only as a variant (that is the `agid-variant` bucket,
  recorded rather than judged). Every other disagreement is a deliberate,
  explained policy judgment, listed below with its reason.

## Buckets

Each disagreement lands in the first bucket that applies, in this order. Total: 478 rows.

| bucket | count | meaning |
|---|---|---|
| missing-past | 26 | AGID lists the form as a standard past of the lemma; moult does not read it so. |
| missing-participle | 9 | AGID lists the form as a standard past participle of the lemma; moult does not read it so. |
| known-limitation | 15 | moult reads the lemma's undoubled -ed spelling as its past; AGID doubles the consonant. Readings are no more precise than lemmas_for, whose stem rules know nothing about doubling. |
| extra-past | 22 | moult reads the form as a past of the lemma; AGID lists it for the lemma in neither slot. |
| extra-participle | 12 | moult reads the form as a past participle of the lemma; AGID lists it for the lemma in neither slot. |
| agid-variant | 394 | moult and AGID agree on every standard entry; moult also accepts a slot where AGID lists the form only as a variant. |

Every row of a judged bucket (all but `known-limitation` and `agid-variant`)
carries its reason from `REASONS` in `diff.py`; the run fails when a judged row
has no reason or a reason has no row.

### missing-past (26)

AGID lists the form as a standard past of the lemma; moult does not read it so.

Deliberate omissions: archaic `-t` spellings (lept, stript, tost), senses WordNet does not have (leaded, payed, relaid), nonstandard or rare forms (bursted, troubleshooted, refit), the modals could and would,, AGID line errors (babysit, undergrown) and zinced, a k-less spelling AGID ranks as a level-1 variant (the policy spells a final c with -cked).

| form | lemma | moult | agid | why |
|---|---|---|---|---|
| babysit | babysit | - | past | AGID error: babysat is the past (see babysat) |
| blent | blend | - | past+pastpart | archaic; the policy leaves it out |
| bogied | bogey | - | past+pastpart | AGID's y-to-ied spelling of bogy; bogeyed is the dictionary form |
| bullshit | bullshit | - | past+pastpart | dictionaries give bullshitted; the zero-change past is colloquial |
| bursted | burst | - | past+pastpart | nonstandard; burst is its own past |
| chapt | chap | - | past+pastpart | archaic -t spelling; the policy leaves it out |
| could | can | - | past+pastpart | modal: WordNet's can (preserve in tins) is a lexical verb, never read as could |
| jacklit | jacklight | - | past+pastpart | rare; dictionaries give jacklighted |
| leaded | lead | - | past+pastpart | lead (cover with lead) that sense is not a WordNet sense of the lemma, so the policy leaves the form out |
| leaved | leave | - | past+pastpart | leave (put out leaves) that sense is not a WordNet sense of the lemma, so the policy leaves the form out |
| lept | leap | - | past+pastpart | archaic -t spelling; the policy leaves it out |
| outstript | outstrip | - | past+pastpart | archaic -t spelling; the policy leaves it out |
| overlept | overleap | - | past+pastpart | archaic -t spelling; the policy leaves it out |
| payed | pay | - | past+pastpart | pay (slacken a rope; coat with pitch) that sense is not a WordNet sense of the lemma, so the policy leaves the form out |
| refit | refit | - | past+pastpart | dictionaries give refitted; refit as a past is rare |
| relaid | relay | - | past+pastpart | relay (lay again) that sense is not a WordNet sense of the lemma, so the policy leaves the form out |
| retrod | retread | - | past | retread (walk again) that sense is not a WordNet sense of the lemma, so the policy leaves the form out |
| slitted | slit | - | past+pastpart | slit (narrow the eyes) that sense is not a WordNet sense of the lemma, so the policy leaves the form out; slit is its own past |
| stript | strip | - | past+pastpart | archaic -t spelling; the policy leaves it out |
| tost | toss | - | past+pastpart | archaic -t spelling; the policy leaves it out |
| troubleshooted | troubleshoot | - | past+pastpart | nonstandard; troubleshot is the past |
| undergrown | undergrow | pastpart | past+pastpart | AGID's three-group line puts its only form in both slots; undergrown is the participle |
| up | up | - | past+pastpart | colloquial ("up and left"); WordNet's up (raise) is regular |
| would | will | - | past+pastpart | modal: WordNet's will (bequeath) is a lexical verb, never read as would |
| wrapt | wrap | - | past+pastpart | archaic -t spelling; the policy leaves it out |
| zinced | zinc | - | past+pastpart | AGID ranks the k-less spelling as a level-1 variant; the policy spells a final c with -cked (panicked, zincked) |

### missing-participle (9)

AGID lists the form as a standard past participle of the lemma; moult does not read it so.

Deliberate omissions: archaic participles AGID still counts as standard (hid, smote, forbid, writ, handwrit, clipt), nonstandard drank, bode (a past only), and retrodden (a sense WordNet does not have).

| form | lemma | moult | agid | why |
|---|---|---|---|---|
| bode | bide | past | past+pastpart | bode is the (archaic) past of bide; the participle is bided |
| clipt | clip | - | pastpart | archaic -t spelling; the policy leaves it out |
| drank | drink | past | past+pastpart | drank as a participle is nonstandard ("has drunk") |
| forbid | forbid | - | pastpart+past(v) | forbid as a participle is archaic; forbidden is standard |
| handwrit | handwrite | - | pastpart | archaic; handwritten is standard |
| hid | hide | past | past+pastpart | hid as a participle is archaic; hidden is standard |
| retrodden | retread | - | pastpart | retread (walk again) that sense is not a WordNet sense of the lemma, so the policy leaves the form out |
| smote | smite | past | past+pastpart | smote as a participle is archaic; smitten is standard |
| writ | write | - | pastpart | archaic participle (writ large); the policy leaves it out |

### known-limitation (15)

moult reads the lemma's undoubled -ed spelling as its past; AGID doubles the consonant. Readings are no more precise than lemmas_for, whose stem rules know nothing about doubling.

The probe spelling (`regular_ed`, no doubling) of a lemma AGID marks irregular whose regular past doubles the final consonant (refitted, stripped). The lemma has no past row, so the `-ed` rule reads the undoubled spelling too: readings are no more precise than `lemmas_for`, whose stem rules know nothing about doubling. Not judged row by row.

| form | lemma | moult | agid |
|---|---|---|---|
| befited | befit | past+pastpart | - |
| blated | blat | past+pastpart | - |
| bullshited | bullshit | past+pastpart | - |
| caned | can | past+pastpart | - |
| chaped | chap | past+pastpart | - |
| cliped | clip | past+pastpart | - |
| outfited | outfit | past+pastpart | - |
| outstriped | outstrip | past+pastpart | - |
| refited | refit | past+pastpart | - |
| retrofited | retrofit | past+pastpart | - |
| shreded | shred | past+pastpart | - |
| striped | strip | past+pastpart | - |
| unfited | unfit | past+pastpart | - |
| uped | up | past+pastpart | - |
| wraped | wrap | past+pastpart | - |

### extra-past (22)

moult reads the form as a past of the lemma; AGID lists it for the lemma in neither slot.

Forms WordNet lists that AGID does not (archaic forms such as abought, gan, reft, uphove; spelling variants such as chevied, swopped, ski'd), which completeness requires the policy to classify; plus four policy judgments (knit, babysat, unwove, undergrew).

| form | lemma | moult | agid | why |
|---|---|---|---|---|
| abought | aby | past+pastpart | - | WordNet lists it (archaic); classified with its historical reading |
| addrest | address | past+pastpart | - | WordNet lists it (archaic); classified with its historical reading |
| babysat | babysit | past+pastpart | pastpart | AGID's line makes babysit the past and babysat the participle only; babysat is the standard past too |
| chevied | chivy | past+pastpart | - | WordNet lists it under this lemma as a spelling variant; AGID files the variant under its own headword |
| chivvied | chivy | past+pastpart | - | WordNet lists it under this lemma as a spelling variant; AGID files the variant under its own headword |
| co-ordinated | coordinate | past+pastpart | - | WordNet lists it under this lemma as a spelling variant; AGID files the variant under its own headword |
| dispread | dispread | past+pastpart | - | AGID guesses this line (`?`: "dispreadded", "dispreaded"); dispread is a prefixed spread and keeps its form, as bespread and overspread do in AGID and WordNet (VERB_PARTS) |
| gan | gin | past | - | WordNet lists it (archaic); classified with its historical reading (gin, begin) |
| gript | grip | past+pastpart | - | WordNet lists it (archaic); classified with its historical reading |
| inwove | inweave | past | - | WordNet lists it (archaic); classified with its historical reading (as wove of weave) |
| knit | knit | past+pastpart | - | knit is a standard past and participle beside knitted (knit her brows, close-knit); AGID lists knitted only |
| outwent | outgo | past | - | WordNet lists it (archaic); classified with its historical reading |
| reft | reave | past+pastpart | - | WordNet lists it (archaic); classified with its historical reading |
| shitted | shit | past+pastpart | - | WordNet lists it beside shat; AGID lists shit and shat |
| ski'd | ski | past+pastpart | - | WordNet lists it under this lemma as a spelling variant; AGID files the variant under its own headword |
| slayed | slay | past+pastpart | - | slayed is current standard usage beside slew/slain (Cambridge, Merriam-Webster), past and participle; AGID lists it as a variant |
| swopped | swap | past+pastpart | - | WordNet lists it under this lemma as a spelling variant; AGID files the variant under its own headword |
| trameled | trammel | past+pastpart | - | WordNet lists it under this lemma as a spelling variant; AGID files the variant under its own headword |
| tramelled | trammel | past+pastpart | - | WordNet lists it under this lemma as a spelling variant; AGID files the variant under its own headword |
| undergrew | undergrow | past | - | policy-added past of undergrow, as grew of grow; AGID's three-group line puts its only form (undergrown) in both slots |
| unwove | unweave | past | - | policy-added past of unweave, as wove of weave; AGID lists the regular unweaved only |
| uphove | upheave | past+pastpart | - | WordNet lists it (archaic); classified with its historical reading |

### extra-participle (12)

moult reads the form as a past participle of the lemma; AGID lists it for the lemma in neither slot.

Regular `-ed` forms that are participles too in a WordNet sense AGID's participle group leaves out (lied, flied, ringed, teared, weaved, retreaded), forms WordNet lists (beholden, outgone, slidden), and regular `-ed` spellings on AGID's guessed (`?`) lines.

| form | lemma | moult | agid | why |
|---|---|---|---|---|
| beholden | behold | pastpart | - | WordNet lists it (archaic); classified with its historical reading (the old participle, now the adjective) |
| flied | fly | past+pastpart | past | baseball sense (hit a fly) is a WordNet sense; "has flied out" is standard, AGID lists the past only |
| inweaved | inweave | past+pastpart | past | a regular -ed is past and participle, as interweaved is; AGID lists the past only |
| lied | lie | past+pastpart | past | WordNet merges lie (recline) and lie (tell an untruth) in one lemma, and "has lied" is standard; AGID lists lied as a past only |
| outgone | outgo | pastpart | - | WordNet lists it (archaic); classified with its historical reading; AGID gives outgo only a guessed regular line |
| retreaded | retread | past+pastpart | past | WordNet's retread (give new treads; use again) is regular in both slots; AGID's participle group has only retrodden |
| ringed | ring | past+pastpart | past | ring (encircle; attach a ring) is regular in both slots ("has ringed the city"); AGID's participle group has only rung |
| shewed | shew | past+pastpart | past | shew is the archaic spelling of show, and showed is a participle too; AGID lists shewed as a past only |
| slidden | slide | pastpart | - | WordNet lists it (archaic); classified with its historical reading |
| teared | tear | past+pastpart | past | tear (fill with tears) is regular in both slots ("her eyes have teared up"); AGID's participle group has only torn |
| unweaved | unweave | past+pastpart | past | a regular -ed is past and participle, as weaved is; AGID lists the past only |
| weaved | weave | past+pastpart | past | weave (sway, zigzag) is regular in both slots ("has weaved through traffic"); AGID's participle group has only woven |

### agid-variant (394)

moult and AGID agree on every standard entry; moult also accepts a slot where AGID lists the form only as a variant.

Recorded, not judged: mostly regular `-ed` readings of lemmas whose AGID line is tagged (`?`, `~`) or levelled, plus policy rows AGID ranks as variants (begat, bespoke, smit, pent, outbidden).

| form | lemma | moult | agid |
|---|---|---|---|
| abrased | abrase | past+pastpart | past(v)+pastpart(v) |
| bodypainted | bodypaint | past+pastpart | past(v)+pastpart(v) |
| deplumated | deplumate | past+pastpart | past(v)+pastpart(v) |
| generaled | general | past+pastpart | past(v)+pastpart(v) |
| lyriced | lyric | past+pastpart | past(v)+pastpart(v) |
| patronaged | patronage | past+pastpart | past(v)+pastpart(v) |
| rubriced | rubric | past+pastpart | past(v)+pastpart(v) |
| spreadeagleed | spreadeagle | past+pastpart | past(v)+pastpart(v) |

## Policy rows AGID disputes

Every `VERB_PARTS` and `VERB_EXTRA_FORMS` row whose lemma AGID covers is
fed through the same comparison. Rows below are policy pairs that fall in a
bucket other than `missing-*` (a missing row is a gap in the policy, not a
dispute).

47 row(s).

| form | lemma | moult | agid | bucket |
|---|---|---|---|---|
| abought | aby | past+pastpart | - | extra-past |
| addrest | address | past+pastpart | - | extra-past |
| babysat | babysit | past+pastpart | pastpart | extra-past |
| begat | beget | past | past(v) | agid-variant |
| beholden | behold | pastpart | - | extra-participle |
| bespoke | bespeak | past+pastpart | past+pastpart(v) | agid-variant |
| bottlefed | bottlefeed | past+pastpart | past(v)+pastpart(v) | agid-variant |
| breastfed | breastfeed | past+pastpart | past(v)+pastpart(v) | agid-variant |
| chidden | chide | pastpart | pastpart(v) | agid-variant |
| costed | cost | past+pastpart | past(v)+pastpart(v) | agid-variant |
| counterstruck | counterstrike | past+pastpart | past(v)+pastpart(v) | agid-variant |
| dispread | dispread | past+pastpart | - | extra-past |
| finedrawn | finedraw | pastpart | pastpart(v) | agid-variant |
| finedrew | finedraw | past | past(v) | agid-variant |
| fistfought | fistfight | past+pastpart | past(v)+pastpart(v) | agid-variant |
| flied | fly | past+pastpart | past | extra-participle |
| gan | gin | past | - | extra-past |
| gript | grip | past+pastpart | - | extra-past |
| handbuilt | handbuild | past+pastpart | past(v)+pastpart(v) | agid-variant |
| inweaved | inweave | past+pastpart | past | extra-participle |
| inwove | inweave | past | - | extra-past |
| knit | knit | past+pastpart | - | extra-past |
| lied | lie | past+pastpart | past | extra-participle |
| outbidden | outbid | pastpart | pastpart(v) | agid-variant |
| outgone | outgo | pastpart | - | extra-participle |
| outwent | outgo | past | - | extra-past |
| overbidden | overbid | pastpart | pastpart(v) | agid-variant |
| oversewn | oversew | pastpart | pastpart(v) | agid-variant |
| pent | pen | past+pastpart | past(v)+pastpart(v) | agid-variant |
| prizefought | prizefight | past+pastpart | past(v)+pastpart(v) | agid-variant |
| reft | reave | past+pastpart | - | extra-past |
| resewn | resew | pastpart | pastpart(v) | agid-variant |
| ringed | ring | past+pastpart | past | extra-participle |
| sharpshot | sharpshoot | past+pastpart | past(v)+pastpart(v) | agid-variant |
| shewed | shew | past+pastpart | past | extra-participle |
| shitted | shit | past+pastpart | - | extra-past |
| ski'd | ski | past+pastpart | - | extra-past |
| slayed | slay | past+pastpart | - | extra-past |
| slidden | slide | pastpart | - | extra-participle |
| smit | smite | pastpart | pastpart(v) | agid-variant |
| teared | tear | past+pastpart | past | extra-participle |
| undergrew | undergrow | past | - | extra-past |
| unlearnt | unlearn | past+pastpart | past(v)+pastpart(v) | agid-variant |
| unweaved | unweave | past+pastpart | past | extra-participle |
| unwove | unweave | past | - | extra-past |
| uphove | upheave | past+pastpart | - | extra-past |
| weaved | weave | past+pastpart | past | extra-participle |

## Generation: past tense and past participle

The second comparison checks what moult generates. For each of the 8276 lemmas above
it takes `past_tense(lemma)` and `past_participle(lemma)` (`cargo xtask-inflect --past`) and
compares each with the first standard entry of the same AGID slot (the first form with no
`~`, `!`, `?` tag and a variant level of at most 1; same layouts as above, so `be` has past
`was` and participle `been`, and `may`, `shall` and `methinks` have no participle slot).
It also checks every `past_tense_forms` and `past_participle_forms` item: it must be an AGID
form of its slot at any level, or a WordNet form of the lemma. `expected-past.tsv` has the
columns `lemma`, `slot`, `moult`, `agid`, `bucket`, sorted; for a `form-not-attested` row
`moult` is the unattested item and `agid` is `-`. A canonical form that equals AGID's
first standard entry has no row.

Total: 419 rows.

| bucket | count | meaning | reason |
|---|---|---|---|
| agid-missing | 358 | AGID has no standard entry in the slot (only tagged or levelled variants, or no group for it), so there is nothing to compare. | Mostly lemmas whose AGID line is guessed (`?`) or levelled, so every entry is a variant; there is no standard entry to compare. |
| us-single-l | 0 | moult spells the form with a single l (traveled); AGID's first standard entry doubles it (travelled). | American canonical spelling: -l is not doubled before -ed in an unstressed syllable. |
| choice-differs | 21 | moult's canonical form is another entry of the same AGID slot (a variant, or a later standard one) for a lemma with a `PAST_CHOICE` row: a deliberate pick. | PAST_CHOICE picks the form deliberately (the sense, the American usage or the current standard); see the row's comment in src/policy.rs. |
| other | 14 | Anything else: not explained by the buckets above. | per row below |
| form-not-attested | 26 | A `*_forms` item that is neither an AGID form of its slot (at any level) nor a WordNet form of the lemma. | The same judged policy forms as the readings comparison above (see REASONS: knit, slayed, weaved, lied, unwove, undergrew ...), plus the `other` rows; the reason is the one given there. |

### agid-missing (358)

The first 40 of 358 rows; the rest are in `expected-past.tsv`.

| lemma | slot | moult | agid |
|---|---|---|---|
| abrase | past | abrased | - |
| abrase | pastpart | abrased | - |
| aby | past | abought | - |
| aby | pastpart | abought | - |
| abye | past | abyed | - |
| abye | pastpart | abyed | - |
| acetylize | past | acetylized | - |
| acetylize | pastpart | acetylized | - |
| aggroup | past | aggrouped | - |
| aggroup | pastpart | aggrouped | - |
| anathemize | past | anathemized | - |
| anathemize | pastpart | anathemized | - |
| ancylose | past | ancylosed | - |
| ancylose | pastpart | ancylosed | - |
| animize | past | animized | - |
| animize | pastpart | animized | - |
| apotheose | past | apotheosed | - |
| apotheose | pastpart | apotheosed | - |
| arborise | past | arborised | - |
| arborise | pastpart | arborised | - |
| astrogate | past | astrogated | - |
| astrogate | pastpart | astrogated | - |
| avianise | past | avianised | - |
| avianise | pastpart | avianised | - |
| azure | past | azured | - |
| azure | pastpart | azured | - |
| bachelor | past | bachelored | - |
| bachelor | pastpart | bachelored | - |
| bebop | past | bebopped | - |
| bebop | pastpart | bebopped | - |
| bedaze | past | bedazed | - |
| bedaze | pastpart | bedazed | - |
| begild | past | begilded | - |
| begild | pastpart | begilded | - |
| bespeckle | past | bespeckled | - |
| bespeckle | pastpart | bespeckled | - |
| bespot | past | bespotted | - |
| bespot | pastpart | bespotted | - |
| birdnest | past | birdnested | - |
| birdnest | pastpart | birdnested | - |

### us-single-l (0)

### choice-differs (21)

| lemma | slot | moult | agid |
|---|---|---|---|
| abide | past | abided | abode |
| abide | pastpart | abided | abode |
| bid | pastpart | bid | bidden |
| bide | past | bided | bode |
| bide | pastpart | bided | bode |
| countersink | past | countersank | countersunk |
| floodlight | past | floodlit | floodlighted |
| floodlight | pastpart | floodlit | floodlighted |
| get | pastpart | gotten | got |
| greenlight | past | greenlit | greenlighted |
| greenlight | pastpart | greenlit | greenlighted |
| lie | past | lay | lied |
| light | past | lit | lighted |
| light | pastpart | lit | lighted |
| ring | past | rang | ringed |
| spit | past | spat | spitted |
| spit | pastpart | spat | spitted |
| tear | past | tore | teared |
| wake | pastpart | woken | waked |
| wind | past | wound | winded |
| wind | pastpart | wound | winded |

### other (14)

| lemma | slot | moult | agid | why |
|---|---|---|---|---|
| babysit | past | babysat | babysit | AGID lists the bare lemma as its past; babysat is the standard past. |
| beware | past | beware | bewared | PAST_DEFECTIVE: beware is used only in the base form; moult leaves it unchanged rather than print bewared. |
| beware | pastpart | beware | bewared | PAST_DEFECTIVE: beware is used only in the base form; moult leaves it unchanged rather than print bewared. |
| can | past | can | could | MODALS are returned unchanged, as by third_person_singular; could is a modal of its own, not generated as the past of the lexical verb can (preserve in tins). |
| can | pastpart | can | could | MODALS are returned unchanged, as by third_person_singular; could is a modal of its own, not generated as the past of the lexical verb can (preserve in tins). |
| cooccur | past | cooccurred | cooccured | AGID misses the doubling of stressed final -r (cooccured); moult doubles as in occurred (PAST_DOUBLE). |
| cooccur | pastpart | cooccurred | cooccured | AGID misses the doubling of stressed final -r (cooccured); moult doubles as in occurred (PAST_DOUBLE). |
| relay | past | relayed | relaid | AGID's relaid is the lay-again sense, which WordNet does not have; WordNet's senses (pass on, broadcast) take relayed. |
| relay | pastpart | relayed | relaid | AGID's relaid is the lay-again sense, which WordNet does not have; WordNet's senses (pass on, broadcast) take relayed. |
| retread | pastpart | retreaded | retrodden | AGID's retrodden is the walk-again sense; WordNet's retread is to put a new tread on a tyre, which takes retreaded. |
| undergrow | past | undergrew | undergrown | AGID's three-group line repeats undergrown in the past slot; moult adds undergrew (VERB_EXTRA_FORMS) by analogy with grew. |
| unweave | past | unwove | unweaved | PAST_CHOICE picks unwove to match weave/wove; WordNet lists unwove, AGID does not. |
| will | past | will | willed | MODALS are returned unchanged, as by third_person_singular; AGID's willed belongs to the lexical will (bequeath, intend), which moult does not separate from the modal. |
| will | pastpart | will | willed | MODALS are returned unchanged, as by third_person_singular; AGID's willed belongs to the lexical will (bequeath, intend), which moult does not separate from the modal. |

### form-not-attested (26)

| lemma | slot | moult | agid |
|---|---|---|---|
| babysit | past | babysat | - |
| beware | past | beware | - |
| beware | pastpart | beware | - |
| can | past | can | - |
| can | pastpart | can | - |
| cooccur | past | cooccurred | - |
| cooccur | pastpart | cooccurred | - |
| dispread | past | dispread | - |
| dispread | pastpart | dispread | - |
| fly | pastpart | flied | - |
| inweave | pastpart | inweaved | - |
| knit | past | knit | - |
| knit | pastpart | knit | - |
| lie | pastpart | lied | - |
| retread | pastpart | retreaded | - |
| ring | pastpart | ringed | - |
| shew | pastpart | shewed | - |
| slay | past | slayed | - |
| slay | pastpart | slayed | - |
| tear | pastpart | teared | - |
| undergrow | past | undergrew | - |
| unweave | past | unwove | - |
| unweave | pastpart | unweaved | - |
| weave | pastpart | weaved | - |
| will | past | will | - |
| will | pastpart | will | - |


## AGID copyright and permission notice

`expected-verb.tsv` and `expected-past.tsv` quote AGID-derived classifications, so AGID's notice from its
README is reproduced verbatim.

```
Automatically Generated Inflection Database (AGID)

Version 2016.01.19

Copyright 2000-2016 by Kevin Atkinson <kevina@gnu.org>
```

```
COPYRIGHT AND SOURCE:

The final product is under the following copyright, as well as any
copyrights mentioned below.

  Copyright 2000-2014 by Kevin Atkinson

  Permission to use, copy, modify, distribute and sell this database,
  the associated scripts, the output created form the scripts and its
  documentation for any purpose is hereby granted without fee,
  provided that the above copyright notice appears in all copies and
  that both that copyright notice and this permission notice appear in
  supporting documentation. Kevin Atkinson makes no representations
  about the suitability of this array for any purpose. It is provided
  "as is" without express or implied warranty.

The part-of-speech database is taken from Alan Beale 2of12id 
and the WordNet database which is under the following copyright:

    This software and database is being provided to you, the LICENSEE, by
    Princeton University under the following license.  By obtaining, using  
    and/or copying this software and database, you agree that you have  
    read, understood, and will comply with these terms and conditions.:  
  
    Permission to use, copy, modify and distribute this software and
    database and its documentation for any purpose and without fee or
    royalty is hereby granted, provided that you agree to comply with  
    the following copyright notice and statements, including the disclaimer,  
    and that the same appear on ALL copies of the software, database and  
    documentation, including modifications that you make for internal  
    use or for distribution.  
  
    WordNet 1.6 Copyright 1997 by Princeton University.  All rights reserved.  
  
    THIS SOFTWARE AND DATABASE IS PROVIDED "AS IS" AND PRINCETON  
    UNIVERSITY MAKES NO REPRESENTATIONS OR WARRANTIES, EXPRESS OR  
    IMPLIED.  BY WAY OF EXAMPLE, BUT NOT LIMITATION, PRINCETON  
    UNIVERSITY MAKES NO REPRESENTATIONS OR WARRANTIES OF MERCHANT-  
    ABILITY OR FITNESS FOR ANY PARTICULAR PURPOSE OR THAT THE USE  
    OF THE LICENSED SOFTWARE, DATABASE OR DOCUMENTATION WILL NOT  
    INFRINGE ANY THIRD PARTY PATENTS, COPYRIGHTS, TRADEMARKS OR  
    OTHER RIGHTS.
  
    The name of Princeton University or Princeton may not be used in  
    advertising or publicity pertaining to distribution of the software  
    and/or database.  Title to copyright in this software, database and  
    any associated documentation shall at all times remain with  
    Princeton University and LICENSEE agrees to preserve same.
```
