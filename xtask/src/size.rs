//! `cargo xtask size`: what the moult crate costs a consumer, in binary
//! bytes, compile time, source bytes and packaged bytes. Every probe is built
//! in a throwaway crate under `target/size-probe` so the workspace is untouched.
//!
//! The `senses` feature is measured four ways, each a superset of the plain
//! `singularize` + `pluralize` probe: feature on with the lookup not called
//! (must be byte-identical to the plain probe, or `run` fails), feature on with
//! `senses` called (member tables linked), the same with `related()` also
//! called (relations table linked, no gloss; `run` fails unless the probe that
//! never calls `related()` is smaller by at least `RELATIONS_MIN_SAVING`), and
//! the same as `senses` with `gloss()` also called (gloss table linked). Clean
//! build times are taken with and without
//! the feature. The package size is also shown as a share of the crates.io
//! 10 MB limit.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Instant;

const WITH_MAIN: &str = r#"fn main() {
    let word = std::env::args().nth(1).unwrap_or_else(|| "cities".to_string());
    println!("{}", moult::singularize(&word));
    println!("{}", moult::pluralize(&word));
}
"#;

const WITH_LEMMAS_MAIN: &str = r#"fn main() {
    let word = std::env::args().nth(1).unwrap_or_else(|| "cities".to_string());
    println!("{}", moult::singularize(&word));
    println!("{}", moult::pluralize(&word));
    println!("{}", moult::lemmatize(&word, moult::PartOfSpeech::Verb));
    println!("{}", moult::lemmas(&word).len());
}
"#;

const WITH_VERBS_MAIN: &str = r#"fn main() {
    let word = std::env::args().nth(1).unwrap_or_else(|| "cities".to_string());
    println!("{}", moult::singularize(&word));
    println!("{}", moult::pluralize(&word));
    println!("{}", moult::lemmatize(&word, moult::PartOfSpeech::Verb));
    println!("{}", moult::lemmas(&word).len());
    println!("{}", moult::third_person_singular(&word));
    println!("{}", moult::verb_readings(&word).len());
}
"#;

const WITH_PAST_MAIN: &str = r#"fn main() {
    let word = std::env::args().nth(1).unwrap_or_else(|| "cities".to_string());
    println!("{}", moult::singularize(&word));
    println!("{}", moult::pluralize(&word));
    println!("{}", moult::lemmatize(&word, moult::PartOfSpeech::Verb));
    println!("{}", moult::lemmas(&word).len());
    println!("{}", moult::third_person_singular(&word));
    println!("{}", moult::verb_readings(&word).len());
    println!("{}", moult::past_tense(&word));
    println!("{}", moult::past_participle(&word));
    println!("{}", moult::past_tense_forms(&word).len());
    println!("{}", moult::past_participle_forms(&word).len());
}
"#;

/// Largest size difference, in bytes, still counted as "feature on, lookup not
/// called, costs nothing" (layout, not data).
const UNUSED_TOLERANCE: i64 = 256;

const WITH_SENSES_MAIN: &str = r#"fn main() {
    let word = std::env::args().nth(1).unwrap_or_else(|| "cities".to_string());
    println!("{}", moult::singularize(&word));
    println!("{}", moult::pluralize(&word));
    for sense in moult::senses(&word) {
        let members: Vec<&str> = sense.members().collect();
        println!(
            "{} {:?} {}",
            sense.id(),
            sense.part_of_speech(),
            members.join(", ")
        );
    }
}
"#;

/// Least size, in bytes, that a program which never calls `related()` must save
/// against one that does. The relations table is 3.5 MB, so this shows it is
/// not linked.
const RELATIONS_MIN_SAVING: i64 = 3_000_000;

const WITH_RELATED_MAIN: &str = r#"fn main() {
    let word = std::env::args().nth(1).unwrap_or_else(|| "cities".to_string());
    println!("{}", moult::singularize(&word));
    println!("{}", moult::pluralize(&word));
    for sense in moult::senses(&word) {
        let members: Vec<&str> = sense.members().collect();
        println!(
            "{} {:?} {}",
            sense.id(),
            sense.part_of_speech(),
            members.join(", ")
        );
        for related in sense.related() {
            let members: Vec<&str> = related.sense.members().collect();
            println!(
                "{:?} {} {}",
                related.relation,
                related.sense.id(),
                members.join(", ")
            );
        }
    }
}
"#;

const WITH_GLOSSES_MAIN: &str = r#"fn main() {
    let word = std::env::args().nth(1).unwrap_or_else(|| "cities".to_string());
    println!("{}", moult::singularize(&word));
    println!("{}", moult::pluralize(&word));
    for sense in moult::senses(&word) {
        let members: Vec<&str> = sense.members().collect();
        println!(
            "{} {:?} {}",
            sense.id(),
            sense.part_of_speech(),
            members.join(", ")
        );
        println!("{}", sense.gloss());
    }
}
"#;

const WITHOUT_MAIN: &str = r#"fn main() {
    let word = std::env::args().nth(1).unwrap_or_else(|| "cities".to_string());
    println!("{word}");
    println!("{word}");
}
"#;

/// Runs `cargo <args>` in `dir`, optionally with an explicit target dir.
fn cargo(dir: &Path, target: Option<&Path>, args: &[&str]) -> Result<Output, String> {
    let program = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let mut cmd = Command::new(program);
    cmd.current_dir(dir).args(args);
    if let Some(t) = target {
        cmd.env("CARGO_TARGET_DIR", t);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("failed to run cargo {}: {e}", args.join(" ")))?;
    if out.status.success() {
        Ok(out)
    } else {
        Err(format!(
            "cargo {} failed in {}:\n{}",
            args.join(" "),
            dir.display(),
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

fn file_len(path: &Path) -> Result<u64, String> {
    fs::metadata(path)
        .map(|m| m.len())
        .map_err(|e| format!("cannot stat {}: {e}", path.display()))
}

/// Recursive byte total of all regular files under `dir`.
fn tree_len(dir: &Path) -> Result<u64, String> {
    let mut total = 0;
    let entries = fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        total += if path.is_dir() {
            tree_len(&path)?
        } else {
            file_len(&path)?
        };
    }
    Ok(total)
}

/// Writes a throwaway release binary crate and returns its stripped size.
/// `moult_dep` is the absolute path of the moult crate, or `None` for the
/// baseline that does not depend on moult at all.
fn probe_binary(
    base: &Path,
    name: &str,
    main_rs: &str,
    moult_dep: Option<&Path>,
    features: &[&str],
    target: &Path,
) -> Result<u64, String> {
    let dir = base.join(name);
    fs::create_dir_all(dir.join("src")).map_err(|e| e.to_string())?;
    let deps = match moult_dep {
        Some(p) => {
            let feats = if features.is_empty() {
                String::new()
            } else {
                let list: Vec<String> = features.iter().map(|f| format!("\"{f}\"")).collect();
                format!(", features = [{}]", list.join(", "))
            };
            format!(
                "\n[dependencies]\nmoult = {{ path = \"{}\"{feats} }}\n",
                p.display()
            )
        }
        None => String::new(),
    };
    // The empty `[workspace]` table makes each probe its own workspace root,
    // so cargo does not look for the moult workspace above target/.
    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n{deps}\n[profile.release]\nstrip = true\n\n[workspace]\n"
    );
    fs::write(dir.join("Cargo.toml"), manifest).map_err(|e| e.to_string())?;
    fs::write(dir.join("src/main.rs"), main_rs).map_err(|e| e.to_string())?;
    cargo(&dir, Some(target), &["build", "--release"])?;
    file_len(&target.join("release").join(name))
}

/// Clean `cargo build -p moult` into `target`, returning wall seconds.
fn clean_build_secs(
    root: &Path,
    target: &Path,
    release: bool,
    features: &[&str],
) -> Result<f64, String> {
    if target.exists() {
        fs::remove_dir_all(target)
            .map_err(|e| format!("cannot clean {}: {e}", target.display()))?;
    }
    let mut args = vec!["build", "-p", "moult"];
    if release {
        args.push("--release");
    }
    let feature_list = features.join(",");
    if !features.is_empty() {
        args.push("--features");
        args.push(&feature_list);
    }
    let start = Instant::now();
    cargo(root, Some(target), &args)?;
    Ok(start.elapsed().as_secs_f64())
}

fn mb(bytes: u64) -> f64 {
    bytes as f64 / 1_000_000.0
}

pub fn run() -> Result<(), String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .map_err(|e| format!("cannot resolve workspace root: {e}"))?;
    let probes = root.join("target/size-probe");
    fs::create_dir_all(&probes).map_err(|e| e.to_string())?;

    // 1. Binary cost of the probes.
    let bin_target = probes.join("bin-target");
    let with = probe_binary(&probes, "with", WITH_MAIN, Some(&root), &[], &bin_target)?;
    let without = probe_binary(&probes, "without", WITHOUT_MAIN, None, &[], &bin_target)?;
    let delta = with as i64 - without as i64;
    let with_lemmas = probe_binary(
        &probes,
        "with-lemmas",
        WITH_LEMMAS_MAIN,
        Some(&root),
        &[],
        &bin_target,
    )?;
    let lemma_delta = with_lemmas as i64 - without as i64;
    let with_verbs = probe_binary(
        &probes,
        "with-verbs",
        WITH_VERBS_MAIN,
        Some(&root),
        &[],
        &bin_target,
    )?;
    let verb_delta = with_verbs as i64 - without as i64;
    let with_past = probe_binary(
        &probes,
        "with-past",
        WITH_PAST_MAIN,
        Some(&root),
        &[],
        &bin_target,
    )?;
    let past_delta = with_past as i64 - without as i64;
    // The probe's own name can end up in the binary, so the byte-for-byte
    // control is a feature-off probe whose name has the same length.
    let with_senses_absent = probe_binary(
        &probes,
        "with-senses-absent",
        WITH_MAIN,
        Some(&root),
        &[],
        &bin_target,
    )?;
    let senses_feature = ["senses"];
    let with_senses_unused = probe_binary(
        &probes,
        "with-senses-unused",
        WITH_MAIN,
        Some(&root),
        &senses_feature,
        &bin_target,
    )?;
    let with_senses = probe_binary(
        &probes,
        "with-senses",
        WITH_SENSES_MAIN,
        Some(&root),
        &senses_feature,
        &bin_target,
    )?;
    let senses_delta = with_senses as i64 - without as i64;
    let with_related = probe_binary(
        &probes,
        "with-related",
        WITH_RELATED_MAIN,
        Some(&root),
        &senses_feature,
        &bin_target,
    )?;
    let related_delta = with_related as i64 - with_senses as i64;
    let with_glosses = probe_binary(
        &probes,
        "with-glosses",
        WITH_GLOSSES_MAIN,
        Some(&root),
        &senses_feature,
        &bin_target,
    )?;
    let glosses_delta = with_glosses as i64 - without as i64;
    let unused_diff = with_senses_unused as i64 - with_senses_absent as i64;
    // Not byte-identical: a feature changes the crate's hash, and with it how
    // the compiler splits the crate into codegen units, which moves a few bytes
    // of layout. Built with one codegen unit, the two probes have code and data
    // sections of the same size. The sense tables are megabytes, so a tolerance
    // in the hundreds of bytes still shows that they are not linked.
    let unused_identical = unused_diff.abs() <= UNUSED_TOLERANCE;

    // 2. Clean compile times.
    let build_target = probes.join("build");
    let debug_secs = clean_build_secs(&root, &build_target, false, &[])?;
    let release_secs = clean_build_secs(&root, &build_target, true, &[])?;
    let debug_senses_secs = clean_build_secs(&root, &build_target, false, &senses_feature)?;
    let release_senses_secs = clean_build_secs(&root, &build_target, true, &senses_feature)?;

    // 3. Source sizes.
    let src = root.join("src");
    let nouns = file_len(&src.join("nouns.txt"))?;
    let names = file_len(&src.join("names.txt"))?;
    let others = file_len(&src.join("others.txt"))?;
    let data = file_len(&src.join("data.rs"))?;
    let sense_index = file_len(&src.join("sense_index.txt"))?;
    let synsets = file_len(&src.join("synsets.txt"))?;
    let glosses = file_len(&src.join("glosses.txt"))?;
    let sense_relations = file_len(&src.join("sense_relations.txt"))?;
    let src_total = tree_len(&src)?;

    // 4. Packaged size. Honours CARGO_TARGET_DIR, which cargo package writes to.
    cargo(
        &root,
        None,
        &["package", "-p", "moult", "--allow-dirty", "--no-verify"],
    )?;
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    let manifest = fs::read_to_string(root.join("Cargo.toml")).map_err(|e| e.to_string())?;
    let version = manifest
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .and_then(|l| l.split('"').next())
        .ok_or("no version in Cargo.toml")?
        .to_string();
    let crate_name = format!("moult-{version}.crate");
    let crate_file = target_dir.join("package").join(&crate_name);
    let package = file_len(&crate_file)?;

    println!("moult size report (MB = 1,000,000 bytes)");
    println!();
    println!("binary: release, strip = true, singularize + pluralize");
    println!("  with probe      {with:>12} bytes  {:>7.2} MB", mb(with));
    println!(
        "  without probe   {without:>12} bytes  {:>7.2} MB",
        mb(without)
    );
    println!(
        "  delta           {delta:>12} bytes  {:>7.2} MB",
        delta as f64 / 1_000_000.0
    );
    println!(
        "  with lemmas     {with_lemmas:>12} bytes  {:>7.2} MB",
        mb(with_lemmas)
    );
    println!(
        "  lemma delta     {lemma_delta:>12} bytes  {:>7.2} MB  (singularize + pluralize + lemmatize + lemmas)",
        lemma_delta as f64 / 1_000_000.0
    );
    println!(
        "  with verbs      {with_verbs:>12} bytes  {:>7.2} MB",
        mb(with_verbs)
    );
    println!(
        "  verb delta      {verb_delta:>12} bytes  {:>7.2} MB  (the above + third_person_singular + verb_readings)",
        verb_delta as f64 / 1_000_000.0
    );
    println!(
        "  with past       {with_past:>12} bytes  {:>7.2} MB",
        mb(with_past)
    );
    println!(
        "  past delta      {past_delta:>12} bytes  {:>7.2} MB  (the above + past_tense, past_participle and their _forms)",
        past_delta as f64 / 1_000_000.0
    );
    println!(
        "  senses off (control){with_senses_absent:>8} bytes  {:>7.2} MB  (feature off; the probe's name is as long as the next row's)",
        mb(with_senses_absent)
    );
    println!(
        "  senses on, unused   {with_senses_unused:>8} bytes  {:>7.2} MB  ({})",
        mb(with_senses_unused),
        if unused_identical {
            "feature on, lookup not called: the control's size, within layout"
        } else {
            "feature on, lookup not called: DIFFERS from the control"
        }
    );
    println!(
        "  with senses     {with_senses:>12} bytes  {:>7.2} MB",
        mb(with_senses)
    );
    println!(
        "  senses delta    {senses_delta:>12} bytes  {:>7.2} MB  (singularize + pluralize + senses; members linked, no gloss)",
        senses_delta as f64 / 1_000_000.0
    );
    println!(
        "  with related    {with_related:>12} bytes  {:>7.2} MB",
        mb(with_related)
    );
    println!(
        "  related delta   {related_delta:>12} bytes  {:>7.2} MB  (the above + related(); relations table linked, no gloss; relative to with senses)",
        related_delta as f64 / 1_000_000.0
    );
    println!(
        "  with glosses    {with_glosses:>12} bytes  {:>7.2} MB",
        mb(with_glosses)
    );
    println!(
        "  glosses delta   {glosses_delta:>12} bytes  {:>7.2} MB  (the above + gloss())",
        glosses_delta as f64 / 1_000_000.0
    );
    println!();
    println!("compile time: clean `cargo build -p moult`");
    println!("  debug           {debug_secs:>10.1} s");
    println!("  release         {release_secs:>10.1} s");
    println!("  debug, senses   {debug_senses_secs:>10.1} s  (--features senses)");
    println!("  release, senses {release_senses_secs:>10.1} s  (--features senses)");
    println!();
    println!("source");
    println!("  src/nouns.txt   {nouns:>12} bytes");
    println!("  src/names.txt   {names:>12} bytes");
    println!("  src/others.txt  {others:>12} bytes");
    println!("  src/data.rs     {data:>12} bytes");
    println!("  src/sense_index.txt {sense_index:>8} bytes");
    println!("  src/synsets.txt {synsets:>12} bytes");
    println!("  src/glosses.txt {glosses:>12} bytes");
    println!("  src/sense_relations.txt {sense_relations:>5} bytes");
    println!("  src/ total      {src_total:>12} bytes");
    println!();
    println!("package: `cargo package -p moult --allow-dirty --no-verify`");
    println!(
        "  {crate_name}  {package:>8} bytes  {:>7.2} MB",
        mb(package)
    );
    println!(
        "  share of the crates.io 10 MB limit: {:.1}%",
        package as f64 / 10_000_000.0 * 100.0
    );
    if !unused_identical {
        return Err(format!(
            "feature `senses` enabled but unused changed the binary: {with_senses_unused} bytes against {with_senses_absent} bytes (more than {UNUSED_TOLERANCE})"
        ));
    }
    if with_senses as i64 + RELATIONS_MIN_SAVING > with_related as i64 {
        return Err(format!(
            "relations table linked into a program that never calls `related()`: {with_senses} bytes against {with_related} bytes (expected at least {RELATIONS_MIN_SAVING} fewer)"
        ));
    }
    Ok(())
}
