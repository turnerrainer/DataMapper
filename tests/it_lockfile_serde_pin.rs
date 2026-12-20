//! Regression pin for the Dec-2026 `security` workflow failure.
//!
//! `serde` / `serde_core` / `serde_derive` 1.0.229 were yanked from
//! crates.io, so `cargo audit --deny warnings` and `cargo deny check
//! advisories` failed on every run. `Cargo.lock` must never again
//! resolve those crates to a yanked release. The full yank check needs
//! network access and runs in CI; this test is the offline guard.
//!
//! The behavioural tests exercise the serde derive path (JSON + YAML)
//! so a lockfile bump that breaks (de)serialization fails here.

use serde::{Deserialize, Serialize};

const YANKED: &[(&str, &str)] = &[
    ("serde", "1.0.229"),
    ("serde_core", "1.0.229"),
    ("serde_derive", "1.0.229"),
];

fn locked_version(lock: &str, name: &str) -> Option<String> {
    let mut lines = lock.lines();
    while let Some(l) = lines.next() {
        if l.trim() == format!("name = \"{name}\"") {
            let v = lines.next()?.trim();
            return v
                .strip_prefix("version = \"")
                .and_then(|s| s.strip_suffix('"'))
                .map(str::to_owned);
        }
    }
    None
}

#[test]
fn lockfile_has_no_known_yanked_serde_release() {
    let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.lock"))
        .expect("read Cargo.lock");
    for (name, bad) in YANKED {
        let got = locked_version(&lock, name).unwrap_or_else(|| panic!("{name} missing"));
        assert_ne!(
            &got, bad,
            "{name} {bad} is yanked on crates.io; run `cargo update -p {name}`"
        );
    }
}

#[test]
fn lock_parser_finds_versions() {
    let lock = "[[package]]\nname = \"serde\"\nversion = \"1.2.3\"\n";
    assert_eq!(locked_version(lock, "serde").as_deref(), Some("1.2.3"));
    assert_eq!(locked_version(lock, "nope"), None);
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Sample {
    name: String,
    n: u32,
    tags: Vec<String>,
    opt: Option<bool>,
}

fn sample() -> Sample {
    Sample {
        name: "a".into(),
        n: 7,
        tags: vec!["x".into(), "y".into()],
        opt: None,
    }
}

#[test]
fn serde_json_roundtrip_with_derive() {
    let s = serde_json::to_string(&sample()).unwrap();
    assert_eq!(serde_json::from_str::<Sample>(&s).unwrap(), sample());
}

#[test]
fn serde_yaml_roundtrip_with_derive() {
    let s = serde_yaml_ng::to_string(&sample()).unwrap();
    assert_eq!(serde_yaml_ng::from_str::<Sample>(&s).unwrap(), sample());
}

#[test]
fn serde_rejects_malformed_input() {
    assert!(serde_json::from_str::<Sample>("{\"name\":1}").is_err());
}
