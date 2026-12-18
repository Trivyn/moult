# Lessons

Mirror of MOOSEDev Lesson records (the graph is canonical).

## Measure a class before curating it
- **Pattern:** proposing a hand-curated list (or a generator refusal) for a whole class of
  words before counting how big that class is in the actual data.
- **Rule:** count each class in the pinned data first. Let a default rule cover the bulk;
  curate or refuse only the genuinely ambiguous rows (tens to low hundreds). If an ambiguous
  class runs into the thousands, pick a structural tie-break instead of a list.
- **Origin:** first P1 draft would have refused every word where both the input and its
  stripped form are WordNet nouns (~460 rows, growing with plural-form lemmas such as arms,
  goods, customs).

## A word list will never be complete
- **Pattern:** answering each new counterexample from an open-ended failure class (non-words
  from guessing at words outside the dictionary) by extending a refusal list or tightening a
  heuristic — four review rounds, a new counterexample each time.
- **Rule:** when the failure class is open-ended, stop patching lists. Pick a structural answer:
  a safe default that never guesses, plus an explicit opt-in for callers who prefer recall.
  Recognise the loop after the second round of the same class, and put the choice to the user.
- **Origin:** user correction, moult 0.1 review round 4 (afterhours → afterhour). The fallback
  became opt-in (`Inflector::builder().guess_unknown(true)`).

## Background CLI runs need closed stdin, and a liveness check
- **Pattern:** `codex exec "<prompt>"` launched as a background job with stdin left open printed
  "Reading additional input from stdin..." and waited for hours; nothing checked it was making
  progress, so the user had to ask.
- **Rule:** run non-interactive CLIs in the background with `< /dev/null`, and check the output
  shows real progress shortly after launch instead of only waiting for the exit notification.
  Judge progress by the output growing past the banner: codex prints "Reading additional input
  from stdin..." as its first line even when stdin is closed, so that line alone is not a hang.
- **Origin:** user correction, moult 0.2.0 review round 1 ("are they done, it's been hours").

## When a canonical form depends on word sense, name every sense
- **Pattern:** I justified PAST_CHOICE `abide → abided` with "abode is archaic" and left out
  that abode belongs to a different sense (dwell, "abide in my abode") from abided
  (tolerate, "abide by").
- **Rule:** for any choice between verb forms, check whether the forms split by sense
  (lie/lay, ring/rang, wind/wound, abide/abode). If they do, the comment names the sense each
  form belongs to and which sense the canonical form serves, not just "archaic" or "rare".
- **Origin:** user correction, moult 0.6.0 step 1 ("abode also has a slightly different meaning").

## Compound verbs that WordNet lists without forms take a wrong regular past
- **Pattern:** the 2026 bump added "mog", whose past came out "moged". A doubling scan then
  found 19 hyphenated compounds and "screenshot" already wrong in 0.6.0 ("air-droped",
  "co-occured"), and a reviewer still found "chicken-fighted" and "film-maked": I had sampled
  the class by suffix instead of enumerating it. The generator accepts such verbs silently.
- **Rule:** enumerate, do not sample. For every verb whose past the crate forms by the regular
  rule, take the last hyphen segment (or every proper suffix that is a verb) as head; where
  the head's past is not regular, compare the compound's past with prefix + the head's. Read
  the whole list (about 330 candidates, nearly all false) and add `PAST_DOUBLE`, `VERB_PARTS`
  or `VERB_EXTRA_FORMS` rows with `tests/cases.rs` rows. Never derive the past from the head
  at run time ("grandstand", "lipstick" and "butterfly" are regular).
- **Decided:** the three verbs that end in a particle ("log-in", "matt-up", "white-out")
  inflect their first element ("logs-in", "logged-in"), by `VERB_EXTRA_FORMS` and
  `THIRD_PERSON` rows (D30).
- **Origin:** measured during the 0.7.0 WordNet 2026 bump and its third review round (not a
  user correction).

## A cargo feature moves a binary by a few bytes even when its code is dropped
- **Pattern:** the probe built with `senses` on and unused was 16 bytes larger than the same
  probe with it off, and a strict equality check in `cargo xtask size` failed. With one
  codegen unit the code and data sections are the same size: the feature changes the crate
  hash and so the codegen-unit split.
- **Rule:** compare against a feature-off control probe with a name of the same length and a
  small tolerance (`UNUSED_TOLERANCE`), not for equality. Keep code shared with the
  feature-off build untouched (`lookup::find`); give gated code its own copy.
- **Origin:** measured during the 0.7.0 senses work (not a user correction).
