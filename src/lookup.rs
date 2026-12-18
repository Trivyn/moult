//! Allocation-free lookups in the generated tables.

use crate::data;

/// Whether `word` is one of the lines of `table` (see [`find`]).
pub(crate) fn contains(table: &str, word: &str) -> bool {
    find(table, word).is_some()
}

/// The line of `table` equal to `word`, as a slice of the table: lower-case
/// words, one per line, each `\n`-terminated, sorted by byte order.
///
/// A binary search over byte offsets. The search range always starts and ends
/// on a line boundary; each probe walks back from the middle to the start of
/// its line, reads the line, and narrows the range.
pub(crate) fn find<'t>(table: &'t str, word: &str) -> Option<&'t str> {
    let t = table.as_bytes();
    let w = word.as_bytes();
    let (mut lo, mut hi) = (0, t.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let start = t[lo..mid]
            .iter()
            .rposition(|&b| b == b'\n')
            .map_or(lo, |i| lo + i + 1);
        let end = t[start..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(t.len(), |i| start + i);
        match t[start..end].cmp(w) {
            core::cmp::Ordering::Equal => return Some(&table[start..end]),
            core::cmp::Ordering::Less => lo = end + 1,
            core::cmp::Ordering::Greater => hi = start,
        }
    }
    None
}

/// The value of `key` in `table`: the text after the tab on the line whose
/// text before the tab is `key`. The lines are `key<TAB>value`, each
/// `\n`-terminated, sorted by the bytes of their keys, which are unique. A
/// key may contain spaces. A `key` containing a tab or a newline is never
/// found.
///
/// The same search as [`find`], comparing only the part of each line before
/// its tab. It is written out here, not shared with `find`, so that the code
/// compiled without the `senses` feature is exactly what it was before the
/// feature existed.
#[cfg(feature = "senses")]
pub(crate) fn value<'t>(table: &'t str, key: &str) -> Option<&'t str> {
    let t = table.as_bytes();
    let k = key.as_bytes();
    let (mut lo, mut hi) = (0, t.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let start = t[lo..mid]
            .iter()
            .rposition(|&b| b == b'\n')
            .map_or(lo, |i| lo + i + 1);
        let end = t[start..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(t.len(), |i| start + i);
        // A line without a tab is all key and has no value.
        let tab = t[start..end].iter().position(|&b| b == b'\t');
        let key_end = tab.map_or(end, |i| start + i);
        match t[start..key_end].cmp(k) {
            core::cmp::Ordering::Equal => return tab.map(|_| &table[key_end + 1..end]),
            core::cmp::Ordering::Less => lo = end + 1,
            core::cmp::Ordering::Greater => hi = start,
        }
    }
    None
}

/// The rows of `table`, sorted by first element, whose first element is `key`.
pub(crate) fn rows<'t>(
    table: &'t [(&'static str, &'static str)],
    key: &str,
) -> &'t [(&'static str, &'static str)] {
    let start = table.partition_point(|row| row.0 < key);
    let end = start + table[start..].partition_point(|row| row.0 == key);
    &table[start..end]
}

/// The `(form, lemma)` rows of `FORM_TO_LEMMA` whose lemma is `key`, in form
/// order, found through the `LEMMA_TO_PLURAL` index.
pub(crate) fn rows_by_lemma(
    key: &str,
) -> impl Iterator<Item = (&'static str, &'static str)> + 'static {
    let index = data::LEMMA_TO_PLURAL;
    let lemma = |i: &u16| data::FORM_TO_LEMMA[usize::from(*i)].1;
    let start = index.partition_point(|i| lemma(i) < key);
    let end = start + index[start..].partition_point(|i| lemma(i) == key);
    index[start..end]
        .iter()
        .map(|&i| data::FORM_TO_LEMMA[usize::from(i)])
}

#[cfg(test)]
mod tests {
    use super::contains;

    #[test]
    fn finds_every_word_and_nothing_else() {
        let table = "ant\nbee\ncat\ndog\neel\nfox\n";
        for w in ["ant", "bee", "cat", "dog", "eel", "fox"] {
            assert!(contains(table, w), "{w}");
        }
        // Before the first, between, after the last, prefixes and extensions.
        for w in [
            "", "a", "an", "ants", "bea", "bees", "cow", "dogs", "fo", "foxes", "zebra",
        ] {
            assert!(!contains(table, w), "{w}");
        }
    }

    #[test]
    fn small_tables() {
        assert!(!contains("", "a"));
        assert!(!contains("", ""));
        assert!(contains("only\n", "only"));
        assert!(!contains("only\n", "on"));
        assert!(contains("a\nb\n", "a") && contains("a\nb\n", "b"));
        assert!(!contains("a\nb\n", "c"));
    }

    #[test]
    fn every_word_of_a_larger_table() {
        let words: alloc::vec::Vec<alloc::string::String> =
            (0..500).map(|i| alloc::format!("w{i:04}x")).collect();
        let table: alloc::string::String = words.iter().map(|w| alloc::format!("{w}\n")).collect();
        for w in &words {
            assert!(contains(&table, w));
            assert!(!contains(&table, &alloc::format!("{w}y")));
        }
    }

    #[cfg(feature = "senses")]
    mod value {
        use super::super::value;

        /// Sorted by key: a space sorts before a letter, so a key that is a
        /// prefix of another comes first.
        const TABLE: &str = "ant\t1\nbee hive\t2 3\ncat\t4\norder\t5\norder of magnitude\t6|7\norderly\t8\nzed\t9\n";

        #[test]
        fn finds_every_key_and_nothing_else() {
            for (key, want) in [
                ("ant", "1"),
                ("bee hive", "2 3"),
                ("cat", "4"),
                ("order", "5"),
                ("order of magnitude", "6|7"),
                ("orderly", "8"),
                ("zed", "9"),
            ] {
                assert_eq!(value(TABLE, key), Some(want), "{key}");
            }
            // Before the first, between, after the last, prefixes and
            // extensions of keys, and parts of a key with spaces.
            for key in [
                "",
                "a",
                "an",
                "ants",
                "bee",
                "bee ",
                "bee hive ",
                "bee hives",
                "beehive",
                "hive",
                "dog",
                "orde",
                "order ",
                "order of",
                "order of magnitudes",
                "orderl",
                "orders",
                "zebra",
                "zeds",
                "zz",
            ] {
                assert_eq!(value(TABLE, key), None, "{key:?}");
            }
        }

        #[test]
        fn a_probe_with_a_tab_or_newline_never_matches() {
            for key in [
                "ant\t1",
                "ant\t",
                "\t1",
                "\t",
                "bee hive\t2 3",
                "order\t5",
                "ant\n",
                "ant\t1\nbee hive",
                "\n",
                "1",
                "2 3",
            ] {
                assert_eq!(value(TABLE, key), None, "{key:?}");
            }
        }

        #[test]
        fn small_tables() {
            assert_eq!(value("", "a"), None);
            assert_eq!(value("", ""), None);
            assert_eq!(value("only\tone\n", "only"), Some("one"));
            assert_eq!(value("only\tone\n", "on"), None);
            assert_eq!(value("only\tone\n", "one"), None);
            assert_eq!(value("a\t1\nb\t2\n", "a"), Some("1"));
            assert_eq!(value("a\t1\nb\t2\n", "b"), Some("2"));
            assert_eq!(value("a\t1\nb\t2\n", "c"), None);
            // A line without a tab has no value, and an empty value is found.
            assert_eq!(value("a\nb\t2\n", "a"), None);
            assert_eq!(value("a\t\nb\t2\n", "a"), Some(""));
        }

        #[test]
        fn every_key_of_a_larger_table() {
            let keys: alloc::vec::Vec<alloc::string::String> =
                (0..500).map(|i| alloc::format!("k{i:04} x")).collect();
            let table: alloc::string::String = keys
                .iter()
                .map(|k| alloc::format!("{k}\tv {k}\n"))
                .collect();
            for k in &keys {
                assert_eq!(value(&table, k), Some(alloc::format!("v {k}").as_str()));
                assert_eq!(value(&table, &alloc::format!("{k}y")), None);
                assert_eq!(value(&table, &k[..k.len() - 2]), None);
            }
        }
    }
}
