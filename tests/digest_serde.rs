//! Serde contract tests for `genesis::digest`: serialized as the `algo:hex`
//! string form in JSON and TOML (add-tagged-digest).

mod common;

use common::TestUnwrap;
use genesis::digest::Digest;
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Holder {
    digest: Digest,
}

const SHA256: &str = "sha256:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";
const FNV8: &str = "fnv1a64:a430d846";
const FNV16: &str = "fnv1a64:a430d846807efeab";

#[test]
fn serializes_as_string_in_json() {
    for s in [SHA256, FNV8, FNV16] {
        let holder = Holder {
            digest: s.parse().require("valid digest"),
        };
        let json = serde_json::to_string(&holder).require("serializes");
        assert_eq!(json, format!(r#"{{"digest":"{s}"}}"#));
    }
}

#[test]
fn deserializes_from_string_in_json() {
    for s in [SHA256, FNV8, FNV16] {
        let json = format!(r#"{{"digest":"{s}"}}"#);
        let holder: Holder = serde_json::from_str(&json).require("deserializes");
        assert_eq!(holder.digest.to_string(), s);
    }
}

#[test]
fn json_round_trip_preserves_equality() {
    let original = Holder {
        digest: SHA256.parse().require("valid digest"),
    };
    let json = serde_json::to_string(&original).require("serializes");
    let back: Holder = serde_json::from_str(&json).require("deserializes");
    assert_eq!(original, back);
}

#[test]
fn serializes_as_string_in_toml() {
    let holder = Holder {
        digest: FNV8.parse().require("valid digest"),
    };
    let toml = toml::to_string(&holder).require("serializes");
    assert_eq!(toml, format!("digest = \"{FNV8}\"\n"));
    let back: Holder = toml::from_str(&toml).require("deserializes");
    assert_eq!(holder, back);
}

#[test]
fn invalid_strings_are_refused_on_deserialize() {
    for bad in [
        r#""9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08""#,
        r#""md5:d41d8cd9""#,
        r#""sha1:da39a3ee""#,
        r#""sha256:short""#,
        r#""fnv1a64:A430D846""#,
    ] {
        let json = format!(r#"{{"digest":{bad}}}"#);
        assert!(
            serde_json::from_str::<Holder>(&json).is_err(),
            "must refuse {bad}"
        );
        let toml = format!("digest = {bad}\n");
        assert!(
            toml::from_str::<Holder>(&toml).is_err(),
            "must refuse {bad} in toml"
        );
    }
}
