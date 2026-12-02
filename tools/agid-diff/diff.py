"""AGID differential for moult's verb readings (dev-only; see DIFFERENCES.md).

Run from the repository root, with the standard library only:

    python3 -I tools/agid-diff/diff.py [--check]

Compares moult's verb readings (`cargo xtask-inflect --verb-readings`) with the
past and past participle forms of Kevin Atkinson's Automatically Generated
Inflection Database (AGID 2016.01.19) for every lower-case WordNet verb
lemma AGID covers (capitalised-only verbs such as Americanize are out of
scope: by design no suffix rule reaches them),
buckets every disagreement by the ordered rules in `bucket()`, and writes
expected-verb.tsv and DIFFERENCES.md. With --check nothing is written; the exit
status is non-zero when a fresh file differs from the committed one. A second
comparison covers generation: moult's `past_tense` and `past_participle` of each
such lemma (`cargo xtask-inflect --past`) against the first standard entry of
AGID's slot, and every `past_tense_forms` / `past_participle_forms` item against
AGID's forms and WordNet's; it writes expected-past.tsv and a section of
DIFFERENCES.md. Either way
the exit status is non-zero when a judged disagreement has no entry in REASONS,
or an entry in REASONS has no disagreement.

The AGID tarball is read from .cache/ (git-ignored) when present, and downloaded
only when absent; either way its SHA-256 must match the pin. Its contents are
untrusted data: only the members `infl.txt` and `README` are read, by exact
name, with no extraction to disk, and nothing in them is executed.
"""
import hashlib
import re
import subprocess
import sys
import tarfile
import urllib.request
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
CACHE = HERE / ".cache"
URL = "https://downloads.sourceforge.net/wordlist/agid-2016.01.19.tar.gz"
SHA256 = "15d2d792d309d2dc838bf75d8abcd3feb36708c219dc5158d4fff70b89e601d1"
TARBALL = CACHE / "agid-2016.01.19.tar.gz"
MEMBER_INFL = "agid-2016.01.19/infl.txt"
MEMBER_README = "agid-2016.01.19/README"
TSV_HEADER = "# agid-sha256: "
SLOTS = ("past", "pastpart")
# AGID's own ordering of verb groups, per lemma whose line departs from
# `past | [past participle |] -ing | -s`: (groups giving the past, groups giving the
# past participle). Every other form of these lemmas is ignored.
SPECIAL = {
    "be": ((0, 1), (2,)),
    "wit": ((0,), (0,)),
    "may": ((0,), ()),
    "shall": ((0,), ()),
    "methinks": ((0,), ()),
}
BUCKETS = [
    ("missing-past", "AGID lists the form as a standard past of the lemma; moult does not read it so."),
    ("missing-participle", "AGID lists the form as a standard past participle of the lemma; moult does not read it so."),
    ("known-limitation", "moult reads the lemma's undoubled -ed spelling as its past; AGID doubles the consonant. Readings are no more precise than lemmas_for, whose stem rules know nothing about doubling."),
    ("extra-past", "moult reads the form as a past of the lemma; AGID lists it for the lemma in neither slot."),
    ("extra-participle", "moult reads the form as a past participle of the lemma; AGID lists it for the lemma in neither slot."),
    ("agid-variant", "moult and AGID agree on every standard entry; moult also accepts a slot where AGID lists the form only as a variant."),
]


# Why each judged disagreement (every bucket but `agid-variant` and
# `known-limitation`) is deliberate, keyed by (form, lemma). A judged row with no
# entry here, or an entry with no row, fails the run: the residual stays explained.
ARCHAIC_T = "archaic -t spelling; the policy leaves it out"
WORDNET_ARCHAIC = "WordNet lists it (archaic); classified with its historical reading"
WORDNET_VARIANT = "WordNet lists it under this lemma as a spelling variant; AGID files the variant under its own headword"
NOT_A_SENSE = "that sense is not a WordNet sense of the lemma, so the policy leaves the form out"
REASONS = {
    # extra-participle
    ("beholden", "behold"): WORDNET_ARCHAIC + " (the old participle, now the adjective)",
    ("finedrawed", "finedraw"): "AGID guesses this line (`?`) and lists the -ed spelling as a variant past only; the -ed rule reads it as past and participle",
    ("finedrawwed", "finedraw"): "AGID guesses this line (`?`) and lists the -ed spelling as a variant past only; the -ed rule reads it as past and participle",
    ("flied", "fly"): "baseball sense (hit a fly) is a WordNet sense; \"has flied out\" is standard, AGID lists the past only",
    ("inweaved", "inweave"): "a regular -ed is past and participle, as interweaved is; AGID lists the past only",
    ("slayed", "slay"): "slayed is current standard usage beside slew/slain (Cambridge, Merriam-Webster), past and participle; AGID lists it as a variant",
    ("lied", "lie"): "WordNet merges lie (recline) and lie (tell an untruth) in one lemma, and \"has lied\" is standard; AGID lists lied as a past only",
    ("outgone", "outgo"): WORDNET_ARCHAIC + "; AGID gives outgo only a guessed regular line",
    ("retreaded", "retread"): "WordNet's retread (give new treads; use again) is regular in both slots; AGID's participle group has only retrodden",
    ("ringed", "ring"): "ring (encircle; attach a ring) is regular in both slots (\"has ringed the city\"); AGID's participle group has only rung",
    ("shewed", "shew"): "shew is the archaic spelling of show, and showed is a participle too; AGID lists shewed as a past only",
    ("slidden", "slide"): WORDNET_ARCHAIC,
    ("teared", "tear"): "tear (fill with tears) is regular in both slots (\"her eyes have teared up\"); AGID's participle group has only torn",
    ("unweaved", "unweave"): "a regular -ed is past and participle, as weaved is; AGID lists the past only",
    ("weaved", "weave"): "weave (sway, zigzag) is regular in both slots (\"has weaved through traffic\"); AGID's participle group has only woven",
    # extra-past
    ("abought", "aby"): WORDNET_ARCHAIC,
    ("addrest", "address"): WORDNET_ARCHAIC,
    ("babysat", "babysit"): "AGID's line makes babysit the past and babysat the participle only; babysat is the standard past too",
    ("chevied", "chivy"): WORDNET_VARIANT,
    ("chivvied", "chivy"): WORDNET_VARIANT,
    ("co-ordinated", "coordinate"): WORDNET_VARIANT,
    ("gan", "gin"): WORDNET_ARCHAIC + " (gin, begin)",
    ("gript", "grip"): WORDNET_ARCHAIC,
    ("inwove", "inweave"): WORDNET_ARCHAIC + " (as wove of weave)",
    ("knit", "knit"): "knit is a standard past and participle beside knitted (knit her brows, close-knit); AGID lists knitted only",
    ("outwent", "outgo"): WORDNET_ARCHAIC,
    ("reft", "reave"): WORDNET_ARCHAIC,
    ("shitted", "shit"): "WordNet lists it beside shat; AGID lists shit and shat",
    ("ski'd", "ski"): WORDNET_VARIANT,
    ("swopped", "swap"): WORDNET_VARIANT,
    ("trameled", "trammel"): WORDNET_VARIANT,
    ("tramelled", "trammel"): WORDNET_VARIANT,
    ("undergrew", "undergrow"): "policy-added past of undergrow, as grew of grow; AGID's three-group line puts its only form (undergrown) in both slots",
    ("unwove", "unweave"): "policy-added past of unweave, as wove of weave; AGID lists the regular unweaved only",
    ("uphove", "upheave"): WORDNET_ARCHAIC,
    # missing-participle
    ("bode", "bide"): "bode is the (archaic) past of bide; the participle is bided",
    ("clipt", "clip"): ARCHAIC_T,
    ("drank", "drink"): "drank as a participle is nonstandard (\"has drunk\")",
    ("forbid", "forbid"): "forbid as a participle is archaic; forbidden is standard",
    ("handwrit", "handwrite"): "archaic; handwritten is standard",
    ("hid", "hide"): "hid as a participle is archaic; hidden is standard",
    ("retrodden", "retread"): "retread (walk again) " + NOT_A_SENSE,
    ("smote", "smite"): "smote as a participle is archaic; smitten is standard",
    ("writ", "write"): "archaic participle (writ large); the policy leaves it out",
    # missing-past
    ("babysit", "babysit"): "AGID error: babysat is the past (see babysat)",
    ("blent", "blend"): "archaic; the policy leaves it out",
    ("bogied", "bogey"): "AGID's y-to-ied spelling of bogy; bogeyed is the dictionary form",
    ("bullshit", "bullshit"): "dictionaries give bullshitted; the zero-change past is colloquial",
    ("bursted", "burst"): "nonstandard; burst is its own past",
    ("chapt", "chap"): ARCHAIC_T,
    ("could", "can"): "modal: WordNet's can (preserve in tins) is a lexical verb, never read as could",
    ("jacklit", "jacklight"): "rare; dictionaries give jacklighted",
    ("leaded", "lead"): "lead (cover with lead) " + NOT_A_SENSE,
    ("leaved", "leave"): "leave (put out leaves) " + NOT_A_SENSE,
    ("lept", "leap"): ARCHAIC_T,
    ("outstript", "outstrip"): ARCHAIC_T,
    ("overlept", "overleap"): ARCHAIC_T,
    ("payed", "pay"): "pay (slacken a rope; coat with pitch) " + NOT_A_SENSE,
    ("refit", "refit"): "dictionaries give refitted; refit as a past is rare",
    ("relaid", "relay"): "relay (lay again) " + NOT_A_SENSE,
    ("retrod", "retread"): "retread (walk again) " + NOT_A_SENSE,
    ("slitted", "slit"): "slit (narrow the eyes) " + NOT_A_SENSE + "; slit is its own past",
    ("stript", "strip"): ARCHAIC_T,
    ("tost", "toss"): ARCHAIC_T,
    ("troubleshooted", "troubleshoot"): "nonstandard; troubleshot is the past",
    ("undergrown", "undergrow"): "AGID's three-group line puts its only form in both slots; undergrown is the participle",
    ("up", "up"): "colloquial (\"up and left\"); WordNet's up (raise) is regular",
    ("would", "will"): "modal: WordNet's will (bequeath) is a lexical verb, never read as would",
    ("wrapt", "wrap"): ARCHAIC_T,
    ("zinced", "zinc"): "AGID ranks the k-less spelling as a level-1 variant; the policy spells a final c with -cked (panicked, zincked)",
}
UNJUDGED = {"agid-variant", "known-limitation"}

# The generation comparison (`past_tense`, `past_participle` and their `_forms`).
PAST_BUCKETS = [
    ("agid-missing", "AGID has no standard entry in the slot (only tagged or levelled variants, or no group for it), so there is nothing to compare."),
    ("us-single-l", "moult spells the form with a single l (traveled); AGID's first standard entry doubles it (travelled)."),
    ("choice-differs", "moult's canonical form is another entry of the same AGID slot (a variant, or a later standard one) for a lemma with a `PAST_CHOICE` row: a deliberate pick."),
    ("other", "Anything else: not explained by the buckets above."),
    ("form-not-attested", "A `*_forms` item that is neither an AGID form of its slot (at any level) nor a WordNet form of the lemma."),
]
PAST_REASONS = {
    "agid-missing": "Mostly lemmas whose AGID line is guessed (`?`) or levelled, so every entry is a variant; there is no standard entry to compare.",
    "us-single-l": "American canonical spelling: -l is not doubled before -ed in an unstressed syllable.",
    "choice-differs": "PAST_CHOICE picks the form deliberately (the sense, the American usage or the current standard); see the row's comment in src/policy.rs.",
    "form-not-attested": "The same judged policy forms as the readings comparison above (see REASONS: knit, slayed, weaved, lied, unwove, undergrew ...), plus the `other` rows; the reason is the one given there.",
}
# Per-row reasons for `other` rows, keyed by (lemma, slot). A row with no entry
# fails --check, as does an entry no `other` row needs.
PAST_OTHER_REASONS = {
    ('babysit', 'past'): 'AGID lists the bare lemma as its past; babysat is the standard past.',
    ('beware', 'past'): 'PAST_DEFECTIVE: beware is used only in the base form; moult leaves it unchanged rather than print bewared.',
    ('beware', 'pastpart'): 'PAST_DEFECTIVE: beware is used only in the base form; moult leaves it unchanged rather than print bewared.',
    ('can', 'past'): 'MODALS are returned unchanged, as by third_person_singular; could is a modal of its own, not generated as the past of the lexical verb can (preserve in tins).',
    ('can', 'pastpart'): 'MODALS are returned unchanged, as by third_person_singular; could is a modal of its own, not generated as the past of the lexical verb can (preserve in tins).',
    ('will', 'past'): "MODALS are returned unchanged, as by third_person_singular; AGID's willed belongs to the lexical will (bequeath, intend), which moult does not separate from the modal.",
    ('will', 'pastpart'): "MODALS are returned unchanged, as by third_person_singular; AGID's willed belongs to the lexical will (bequeath, intend), which moult does not separate from the modal.",
    ('cooccur', 'past'): 'AGID misses the doubling of stressed final -r (cooccured); moult doubles as in occurred (PAST_DOUBLE).',
    ('cooccur', 'pastpart'): 'AGID misses the doubling of stressed final -r (cooccured); moult doubles as in occurred (PAST_DOUBLE).',
    ('relay', 'past'): "AGID's relaid is the lay-again sense, which WordNet does not have; WordNet's senses (pass on, broadcast) take relayed.",
    ('relay', 'pastpart'): "AGID's relaid is the lay-again sense, which WordNet does not have; WordNet's senses (pass on, broadcast) take relayed.",
    ('retread', 'pastpart'): "AGID's retrodden is the walk-again sense; WordNet's retread is to put a new tread on a tyre, which takes retreaded.",
    ('undergrow', 'past'): "AGID's three-group line repeats undergrown in the past slot; moult adds undergrew (VERB_EXTRA_FORMS) by analogy with grew.",
    ('unweave', 'past'): 'PAST_CHOICE picks unwove to match weave/wove; WordNet lists unwove, AGID does not.',
}
# Notes rendered under each bucket heading: what remains there and why.
NOTES = {
    "missing-past": "Deliberate omissions: archaic `-t` spellings (lept, stript, tost), senses WordNet does not have (leaded, payed, relaid), nonstandard or rare forms (bursted, troubleshooted, refit), the modals could and would,, AGID line errors (babysit, undergrown) and zinced, a k-less spelling AGID ranks as a level-1 variant (the policy spells a final c with -cked).",
    "missing-participle": "Deliberate omissions: archaic participles AGID still counts as standard (hid, smote, forbid, writ, handwrit, clipt), nonstandard drank, bode (a past only), and retrodden (a sense WordNet does not have).",
    "known-limitation": "The probe spelling (`regular_ed`, no doubling) of a lemma AGID marks irregular whose regular past doubles the final consonant (refitted, stripped). The lemma has no past row, so the `-ed` rule reads the undoubled spelling too: readings are no more precise than `lemmas_for`, whose stem rules know nothing about doubling. Not judged row by row.",
    "extra-past": "Forms WordNet lists that AGID does not (archaic forms such as abought, gan, reft, uphove; spelling variants such as chevied, swopped, ski'd), which completeness requires the policy to classify; plus four policy judgments (knit, babysat, unwove, undergrew).",
    "extra-participle": "Regular `-ed` forms that are participles too in a WordNet sense AGID's participle group leaves out (lied, flied, ringed, teared, weaved, retreaded), forms WordNet lists (beholden, outgone, slidden), and regular `-ed` spellings on AGID's guessed (`?`) lines.",
    "agid-variant": "Recorded, not judged: mostly regular `-ed` readings of lemmas whose AGID line is tagged (`?`, `~`) or levelled, plus policy rows AGID ranks as variants (begat, bespoke, smit, pent, outbidden).",
}


MAX_TARBALL = 8 * 1024 * 1024  # the pinned tarball is ~0.9 MB


def copy_limited(src, dst):
    """Copy the stream `src` to `dst` in chunks, refusing past MAX_TARBALL."""
    total = 0
    while True:
        chunk = src.read(1 << 16)
        if not chunk:
            return
        total += len(chunk)
        if total > MAX_TARBALL:
            sys.exit("AGID download exceeds %d bytes; refusing it" % MAX_TARBALL)
        dst.write(chunk)


def fetch():
    CACHE.mkdir(exist_ok=True)
    if not TARBALL.exists():
        print("downloading %s" % URL, file=sys.stderr)
        part = TARBALL.with_suffix(".part")
        with urllib.request.urlopen(URL, timeout=120) as r, open(part, "wb") as out:
            copy_limited(r, out)
        part.replace(TARBALL)
    if TARBALL.stat().st_size > MAX_TARBALL:
        sys.exit("%s is larger than %d bytes; refusing it" % (TARBALL, MAX_TARBALL))
    h = hashlib.sha256()
    with open(TARBALL, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    got = h.hexdigest()
    if got != SHA256:
        sys.exit("%s has sha256 %s, expected %s; refusing to use it" % (TARBALL, got, SHA256))


def read_member(name):
    with tarfile.open(TARBALL, "r:gz") as t:
        f = t.extractfile(t.getmember(name))
        if f is None:
            sys.exit("%s is not a regular file in the tarball" % name)
        return f.read().decode("latin-1")


ENTRY = re.compile(r"^([A-Za-z'][A-Za-z'\-]*?)([~<!?]*)(?: (\d+(?:\.\d+)?))?(?: \{[^}]*\})?$")


def parse_entry(text):
    """(form, standard) of one individual entry, or None when it does not parse."""
    m = ENTRY.match(text.strip())
    if not m:
        return None
    form, tags, level = m.group(1), m.group(2), m.group(3)
    standard = not (set(tags) & set("~!?")) and (level is None or float(level) <= 1)
    return form, standard


def parse_agid(text, universe):
    """lemma -> slot -> form -> standard, for the lemmas in `universe`."""
    out = {}
    for line in text.splitlines():
        m = re.match(r"(\S+) V\??: (.*)$", line)
        if not m or m.group(1) not in universe:
            continue
        lemma = m.group(1)
        groups = [[parse_entry(e) for e in g.split(", ")] for g in m.group(2).split(" | ")]
        if lemma in SPECIAL:
            past_groups, part_groups = SPECIAL[lemma]
        elif len(groups) == 3:
            past_groups, part_groups = (0,), (0,)
        elif len(groups) == 4:
            past_groups, part_groups = (0,), (1,)
        else:
            sys.exit("unexpected AGID verb line: %s" % line)
        slots = out.setdefault(lemma, {"past": {}, "pastpart": {}})
        for slot, idxs in (("past", past_groups), ("pastpart", part_groups)):
            for i in idxs:
                for e in groups[i]:
                    if e is None:
                        sys.exit("unparsed AGID entry in: %s" % line)
                    form, std = e
                    slots[slot][form] = slots[slot].get(form, False) or std
    return out


def first_standard(slotmap):
    """The first form of an AGID slot that is standard (dicts keep insertion order)."""
    return next((f for f, std in slotmap.items() if std), None)


def moult_past(words):
    """word -> (past, participle, past forms, participle forms) from `--past`."""
    r = subprocess.run(
        ["cargo", "run", "-q", "-p", "xtask", "--release", "--features", "inflect", "--", "inflect", "--past"],
        cwd=ROOT, input="\n".join(words) + "\n", capture_output=True, text=True, check=True,
    )
    res = {}
    for line in r.stdout.split("\n"):
        if line:
            w, past, part, pf, qf = line.split("\t")
            res[w] = (past, part, pf.split("|"), qf.split("|"))
    return res


def past_bucket(moult, agid_first, slotmap, lemma, choice):
    """The bucket of a slot whose canonical form disagrees with AGID's, else None."""
    if agid_first is None:
        return "agid-missing"
    if moult == agid_first:
        return None
    if moult.endswith("led") and agid_first == moult[:-2] + "led":
        return "us-single-l"
    if moult in slotmap and lemma in choice:
        return "choice-differs"
    return "other"


def build_past(agid, generated, wn_forms, choice):
    """Rows (lemma, slot, moult, agid, bucket) of the generation comparison."""
    rows = []
    for lemma, slots in agid.items():
        past, part, pforms, qforms = generated[lemma]
        for slot, form, forms in (("past", past, pforms), ("pastpart", part, qforms)):
            slotmap = slots[slot]
            first = first_standard(slotmap)
            b = past_bucket(form, first, slotmap, lemma, choice)
            if b:
                rows.append((lemma, slot, form, first or "-", b))
            for f in forms:
                if f not in slotmap and (f, lemma) not in wn_forms:
                    rows.append((lemma, slot, f, "-", "form-not-attested"))
    rows.sort()
    return rows


def choice_lemmas(src):
    """The lemmas of the PAST_CHOICE rows in src/policy.rs."""
    return set(re.findall(r'^\s*\("([^"]*)", "[^"]*", "[^"]*"\)', rust_block(src, "PAST_CHOICE"), re.M))


def tsv_past(rows):
    lines = [TSV_HEADER + SHA256, "lemma\tslot\tmoult\tagid\tbucket"]
    lines += ["\t".join(r) for r in rows]
    return "\n".join(lines) + "\n"


def md_past(rows, n_lemmas):
    counts = Counter(r[4] for r in rows)
    o = ["## Generation: past tense and past participle\n"]
    o.append("""The second comparison checks what moult generates. For each of the %d lemmas above
it takes `past_tense(lemma)` and `past_participle(lemma)` (`cargo xtask-inflect --past`) and
compares each with the first standard entry of the same AGID slot (the first form with no
`~`, `!`, `?` tag and a variant level of at most 1; same layouts as above, so `be` has past
`was` and participle `been`, and `may`, `shall` and `methinks` have no participle slot).
It also checks every `past_tense_forms` and `past_participle_forms` item: it must be an AGID
form of its slot at any level, or a WordNet form of the lemma. `expected-past.tsv` has the
columns `lemma`, `slot`, `moult`, `agid`, `bucket`, sorted; for a `form-not-attested` row
`moult` is the unattested item and `agid` is `-`. A canonical form that equals AGID's
first standard entry has no row.
""" % n_lemmas)
    o.append("Total: %d rows.\n" % len(rows))
    o.append("| bucket | count | meaning | reason |\n|---|---|---|---|")
    for name, desc in PAST_BUCKETS:
        o.append("| %s | %d | %s | %s |" % (name, counts.get(name, 0), desc, PAST_REASONS.get(name, "per row below")))
    o.append("")
    for name, desc in PAST_BUCKETS:
        sub = [r for r in rows if r[4] == name]
        o.append("### %s (%d)\n" % (name, len(sub)))
        if not sub:
            continue
        if name == "other":
            o.append("| lemma | slot | moult | agid | why |\n|---|---|---|---|---|")
            for r in sub:
                o.append("| %s | %s | %s | %s | %s |" % (r[:4] + (PAST_OTHER_REASONS.get((r[0], r[1]), "UNJUDGED"),)))
        elif name in ("form-not-attested", "agid-missing") and len(sub) > 40:
            o.append("The first 40 of %d rows; the rest are in `expected-past.tsv`.\n" % len(sub))
            o.append("| lemma | slot | moult | agid |\n|---|---|---|---|")
            for r in sub[:40]:
                o.append("| %s | %s | %s | %s |" % r[:4])
        else:
            o.append("| lemma | slot | moult | agid |\n|---|---|---|---|")
            for r in sub:
                o.append("| %s | %s | %s | %s |" % r[:4])
        o.append("")
    return "\n".join(o) + "\n"


def rust_block(src, name):
    m = re.search(r"static %s: &\[[^\]]*\] = &\[\n(.*?)\n\];" % name, src, re.S)
    if not m:
        sys.exit("cannot find %s" % name)
    return m.group(1)


def policy_pairs(src):
    """(form, lemma) of every VERB_PARTS and VERB_EXTRA_FORMS row."""
    pairs = set()
    for name, lemma_first in (("VERB_PARTS", True), ("VERB_EXTRA_FORMS", False)):
        for line in rust_block(src, name).splitlines():
            line = re.sub(r"//.*", "", line)
            m = re.match(r'\s*\(\s*"([^"]*)"\s*,\s*"([^"]*)"', line)
            if m:
                a, b = m.groups()
                pairs.add((b, a) if lemma_first else (a, b))
    return pairs


def wordnet_verb_forms(src):
    """(form, lemma) of every WordNet verb form in src/data.rs."""
    return set(re.findall(r'^\s*\("([^"]*)", "([^"]*)"\),$', rust_block(src, "VERB_FORMS"), re.M))


def regular_ed(lemma):
    """The regular -ed spelling of a lemma, without consonant doubling (abet gives
    "abeted"): the probe of whether a policy row blocks the -ed reading."""
    if lemma.endswith("e"):
        return lemma + "d"
    if lemma.endswith("y") and len(lemma) > 1 and lemma[-2] not in "aeiou":
        return lemma[:-1] + "ied"
    return lemma + "ed"


def regular_spellings(lemma):
    """Every regular -ed spelling of a lemma: the plain one, the doubled final
    consonant (abetted) and -cked (panicked)."""
    return {regular_ed(lemma), lemma + "ed", lemma + lemma[-1] + "ed", lemma + "ked"}


def is_irregular(lemma, slots):
    """Whether AGID lists any past or participle (standard or variant) for the lemma
    that is not a regular -ed spelling (bought, cut, abode): blocking matters there."""
    return any(f not in regular_spellings(lemma) for s in SLOTS for f in slots[s])


def is_undoubled(form, lemma, slots):
    """Whether `form` is the probe spelling of a lemma whose regular past AGID spells
    with a doubled final consonant ("refited" beside "refitted")."""
    if lemma[-1] not in "bcdfgklmnprstvz":
        return False  # w, x and y never double ("finedrawwed" is AGID noise)
    doubled = lemma + lemma[-1] + "ed"
    return form == regular_ed(lemma) and any(doubled in slots[s] for s in SLOTS)


def verb_readings(words):
    r = subprocess.run(
        ["cargo", "run", "-q", "-p", "xtask", "--release", "--features", "inflect", "--", "inflect", "--verb-readings"],
        cwd=ROOT, input="\n".join(words) + "\n", capture_output=True, text=True, check=True,
    )
    res = {}
    for line in r.stdout.split("\n"):
        if not line:
            continue
        w, _, rest = line.partition("\t")
        readings = {}
        for part in rest.split(";") if rest else []:
            lemma, _, forms = part.partition(":")
            readings[lemma] = set(forms.split("+")) if forms else set()
        res[w] = readings
    return res


def fmt_moult(forms):
    return "+".join(s for s in SLOTS if s in forms) or "-"


def fmt_agid(std, var):
    parts = [s for s in SLOTS if s in std] + ["%s(v)" % s for s in SLOTS if s in var]
    return "+".join(parts) or "-"


def bucket(moult, std, var, undoubled):
    """The one bucket of a disagreeing (form, lemma), or None when they agree.
    `undoubled` says the form is the lemma's undoubled -ed probe (is_undoubled)."""
    missing = std - moult
    extra = moult - (std | var)
    if "past" in missing:
        return "missing-past"
    if "pastpart" in missing:
        return "missing-participle"
    if extra and undoubled:
        return "known-limitation"
    if "past" in extra:
        return "extra-past"
    if "pastpart" in extra:
        return "extra-participle"
    if moult & var:
        return "agid-variant"
    return None


def build(agid, universe, readings, policy):
    rows = []
    pairs = set()
    for lemma, slots in agid.items():
        for slot in SLOTS:
            for f in slots[slot]:
                pairs.add((f, lemma))
    for f, rs in readings.items():
        for lemma in rs:
            if lemma in agid:
                pairs.add((f, lemma))
    for f, lemma in pairs:
        slots = agid[lemma]
        std = {s for s in SLOTS if slots[s].get(f) is True}
        var = {s for s in SLOTS if slots[s].get(f) is False} - std
        moult = {s for s in SLOTS if s in readings.get(f, {}).get(lemma, set())}
        b = bucket(moult, std, var, is_undoubled(f, lemma, slots))
        if b:
            rows.append((f, lemma, fmt_moult(moult), fmt_agid(std, var), b))
    rows.sort()
    return rows


def tsv(rows):
    lines = [TSV_HEADER + SHA256, "form\tlemma\tmoult\tagid\tbucket"]
    lines += ["\t".join(r) for r in rows]
    return "\n".join(lines) + "\n"


def notice(readme):
    lines = readme.splitlines()
    head = "\n".join(lines[:5])
    start = readme.index("COPYRIGHT AND SOURCE:")
    end = readme.index("Alan Beale 2of12id.txt is indirectly")
    return head, readme[start:end].rstrip()


def md(rows, n_lemmas, n_forms, policy, readme, past_rows):
    counts = Counter(r[4] for r in rows)
    head, body = notice(readme)
    o = []
    o.append("# AGID differential\n")
    o.append("""Dev-only, not shipped, not run in CI. It compares moult's verb readings, and then
its generated past tense and past participle (last section), with the
past and past participle forms of the Automatically Generated Inflection
Database (AGID 2016.01.19, Kevin Atkinson), for every lower-case WordNet verb lemma AGID
covers. Run from the repository root (Python 3 standard library only):

```sh
python3 -I tools/agid-diff/diff.py          # rewrite expected-verb.tsv, expected-past.tsv and DIFFERENCES.md
python3 -I tools/agid-diff/diff.py --check  # fail if any would change, or a judged row has no reason
```

The script reads `.cache/agid-2016.01.19.tar.gz` (git-ignored; downloaded from
%s only when absent) and refuses any file whose SHA-256 is not
`%s`. Only `infl.txt` and `README` are read, by exact member name, as
latin-1 text and never executed. moult's side comes from
`cargo xtask-inflect --verb-readings`. `expected-verb.tsv` has the columns
`form`, `lemma`, `moult`, `agid`, `bucket`, sorted; `moult` and `agid` list the
slots `past` and `pastpart` (`-` for none); `agid` marks a slot where the
form is only a variant as `past(v)`. The TSV changes whenever moult's verb
tables do, which is the point: it shows what a policy change did.
""" % (URL, SHA256))
    o.append("## What is compared\n")
    o.append("""- Universe: the lower-case WordNet verb lemmas in `src/verbs.txt` that have an AGID
  `V` or `V?` entry (%d lemmas).
- Forms fed to moult (%d): every past and past participle AGID lists for those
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
""" % (n_lemmas, n_forms))
    o.append("## Buckets\n")
    o.append("Each disagreement lands in the first bucket that applies, in this order. Total: %d rows.\n" % len(rows))
    o.append("| bucket | count | meaning |\n|---|---|---|")
    for name, desc in BUCKETS:
        o.append("| %s | %d | %s |" % (name, counts.get(name, 0), desc))
    o.append("")
    o.append("""Every row of a judged bucket (all but `known-limitation` and `agid-variant`)
carries its reason from `REASONS` in `diff.py`; the run fails when a judged row
has no reason or a reason has no row.
""")
    for name, desc in BUCKETS:
        sub = [r for r in rows if r[4] == name]
        o.append("### %s (%d)\n" % (name, len(sub)))
        o.append(desc + "\n")
        o.append(NOTES[name] + "\n")
        if not sub:
            continue
        if name in UNJUDGED:
            step = max(1, len(sub) // 8)
            o.append("| form | lemma | moult | agid |\n|---|---|---|---|")
            for r in (sub if name == "known-limitation" else sub[::step][:8]):
                o.append("| %s | %s | %s | %s |" % r[:4])
        else:
            o.append("| form | lemma | moult | agid | why |\n|---|---|---|---|---|")
            for r in sub:
                o.append("| %s | %s | %s | %s | %s |" % (r[:4] + (REASONS.get((r[0], r[1]), "UNEXPLAINED"),)))
        o.append("")
    o.append("## Policy rows AGID disputes\n")
    o.append("""Every `VERB_PARTS` and `VERB_EXTRA_FORMS` row whose lemma AGID covers is
fed through the same comparison. Rows below are policy pairs that fall in a
bucket other than `missing-*` (a missing row is a gap in the policy, not a
dispute).
""")
    disputed = [r for r in rows if (r[0], r[1]) in policy and not r[4].startswith("missing")]
    o.append("%d row(s).\n" % len(disputed))
    if disputed:
        o.append("| form | lemma | moult | agid | bucket |\n|---|---|---|---|---|")
        for r in disputed:
            o.append("| %s | %s | %s | %s | %s |" % r)
        o.append("")
    o.append(md_past(past_rows, n_lemmas))
    o.append("## AGID copyright and permission notice\n")
    o.append("""`expected-verb.tsv` and `expected-past.tsv` quote AGID-derived classifications, so AGID's notice from its
README is reproduced verbatim.
""")
    o.append("```\n" + head + "\n```\n")
    o.append("```\n" + body + "\n```")
    return "\n".join(o) + "\n"


def main():
    check = "--check" in sys.argv[1:]
    fetch()
    verbs = {l.strip() for l in (ROOT / "src" / "verbs.txt").read_text(encoding="utf-8").splitlines() if l.strip()}
    agid = parse_agid(read_member(MEMBER_INFL), verbs)
    readme = read_member(MEMBER_README)
    data_src = (ROOT / "src" / "data.rs").read_text(encoding="utf-8")
    policy = {p for p in policy_pairs((ROOT / "src" / "policy.rs").read_text(encoding="utf-8")) if p[1] in agid}
    forms = set(agid)
    for lemma, slots in agid.items():
        if is_irregular(lemma, slots):
            forms.add(regular_ed(lemma))
        for s in SLOTS:
            forms |= set(slots[s])
    forms |= {f for f, l in wordnet_verb_forms(data_src) if l in agid}
    forms |= {f for f, _ in policy}
    forms = {f for f in forms if f and not re.search(r"\s", f)}
    readings = verb_readings(sorted(forms))
    rows = build(agid, verbs, readings, policy)
    generated = moult_past(sorted(agid))
    wn_forms = wordnet_verb_forms(data_src)
    choice = choice_lemmas((ROOT / "src" / "policy.rs").read_text(encoding="utf-8"))
    past_rows = build_past(agid, generated, wn_forms, choice)
    new_tsv = tsv(rows)
    new_md = md(rows, len(agid), len(forms), policy, readme, past_rows)
    files = {
        HERE / "expected-verb.tsv": new_tsv,
        HERE / "expected-past.tsv": tsv_past(past_rows),
        HERE / "DIFFERENCES.md": new_md,
    }
    judged = {(r[0], r[1]) for r in rows if r[4] not in UNJUDGED}
    unexplained = sorted(judged - set(REASONS))
    stale = sorted(set(REASONS) - judged)
    for pair in unexplained:
        print("unexplained: %s %s" % pair, file=sys.stderr)
    for pair in stale:
        print("stale reason: %s %s" % pair, file=sys.stderr)
    other = {(r[0], r[1]) for r in past_rows if r[4] == "other"}
    for r in past_rows:
        if r[4] == "other" and (r[0], r[1]) not in PAST_OTHER_REASONS:
            print("unjudged other: %s %s moult=%s agid=%s" % r[:4], file=sys.stderr)
            unexplained.append((r[0], r[1]))
    for pair in sorted(set(PAST_OTHER_REASONS) - other):
        print("stale past reason: %s %s" % pair, file=sys.stderr)
        stale.append(pair)
    if check:
        bad = False
        for p, text in files.items():
            old = p.read_text(encoding="utf-8") if p.exists() else ""
            if old != text:
                print("%s differs from a fresh run" % p.name, file=sys.stderr)
                bad = True
        if bad or unexplained or stale:
            sys.exit(1)
        print("expected-verb.tsv, expected-past.tsv and DIFFERENCES.md are up to date (%d + %d rows)" % (len(rows), len(past_rows)))
        return
    for p, text in files.items():
        p.write_text(text, encoding="utf-8")
    counts = Counter(r[4] for r in rows)
    print("%d lemmas, %d forms fed, %d rows" % (len(agid), len(forms), len(rows)))
    for name, _ in BUCKETS:
        print("  %-20s %d" % (name, counts.get(name, 0)))
    pcounts = Counter(r[4] for r in past_rows)
    print("generation: %d rows" % len(past_rows))
    for name, _ in PAST_BUCKETS:
        print("  %-20s %d" % (name, pcounts.get(name, 0)))
    if unexplained or stale:
        sys.exit(1)


main()
