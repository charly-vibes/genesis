//! Strict parsing tests for `genesis::digest` (add-tagged-digest).

use genesis::digest::{Digest, DigestAlgo};

const SHA256_64: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

#[test]
fn sha256_round_trips() {
    let input = format!("sha256:{SHA256_64}");
    let d: Digest = input.parse().expect("valid sha256 digest");
    assert_eq!(d.algo(), DigestAlgo::Sha256);
    assert_eq!(d.hex(), SHA256_64);
    assert_eq!(d.to_string(), input);
}

#[test]
fn fnv1a64_full_length_round_trips() {
    let input = "fnv1a64:a430d846807efeab";
    let d: Digest = input.parse().expect("valid fnv1a64 digest");
    assert_eq!(d.algo(), DigestAlgo::Fnv1a64);
    assert_eq!(d.hex(), "a430d846807efeab");
    assert_eq!(d.to_string(), input);
}

#[test]
fn fnv1a64_truncated_form_round_trips() {
    let input = "fnv1a64:a430d846";
    let d: Digest = input.parse().expect("valid truncated fnv1a64 digest");
    assert_eq!(d.algo(), DigestAlgo::Fnv1a64);
    assert_eq!(d.hex(), "a430d846");
    assert_eq!(d.to_string(), input);
}

#[test]
fn constructor_validates_like_parsing() {
    assert!(Digest::new(DigestAlgo::Sha256, SHA256_64).is_ok());
    assert!(Digest::new(DigestAlgo::Fnv1a64, "a430d846").is_ok());
    assert!(Digest::new(DigestAlgo::Fnv1a64, "a430d846807efeab").is_ok());
    assert!(Digest::new(DigestAlgo::Sha256, "a430d846").is_err());
}

#[test]
fn untagged_hex_is_refused_naming_algo_hex_form() {
    let err = format!("sha256:{SHA256_64}")
        .strip_prefix("sha256:")
        .unwrap()
        .parse::<Digest>()
        .expect_err("untagged hex must be refused");
    assert!(
        err.to_string().contains("algo:hex"),
        "error must name the expected algo:hex form: {err}"
    );
}

#[test]
fn unknown_algorithm_is_refused_naming_allowed_algorithms() {
    for input in ["md5:d41d8cd9807efeab", "sha1:da39a3ee5d6a51cf"] {
        let err = input
            .parse::<Digest>()
            .expect_err("unknown algorithm must be refused");
        let msg = err.to_string();
        assert!(msg.contains("sha256"), "error must allow sha256: {msg}");
        assert!(msg.contains("fnv1a64"), "error must allow fnv1a64: {msg}");
    }
}

#[test]
fn wrong_sha256_length_is_refused() {
    let err = format!("sha256:{}", &SHA256_64[..40])
        .parse::<Digest>()
        .expect_err("40-hex sha256 must be refused");
    assert!(
        err.to_string().contains("64"),
        "error must name the expected length: {err}"
    );
}

#[test]
fn wrong_fnv1a64_length_is_refused() {
    let err = "fnv1a64:a430"
        .parse::<Digest>()
        .expect_err("4-hex fnv1a64 must be refused");
    assert!(err.to_string().contains("16"), "{err}");
    assert!(err.to_string().contains("8"), "{err}");
}

#[test]
fn uppercase_digits_are_refused_not_lowercased() {
    let upper = format!("sha256:{}", SHA256_64.to_uppercase());
    let err = upper
        .parse::<Digest>()
        .expect_err("uppercase hex must be refused");
    assert!(
        err.to_string().contains("lowercase"),
        "error must name the lowercase requirement: {err}"
    );
    let err = "fnv1a64:A430D846"
        .parse::<Digest>()
        .expect_err("uppercase truncated hex must be refused");
    assert!(err.to_string().contains("lowercase"), "{err}");
}

#[test]
fn non_hex_digits_are_refused() {
    assert!(
        "sha256:zz86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
            .parse::<Digest>()
            .is_err()
    );
    assert!("fnv1a64:a430d8g6".parse::<Digest>().is_err());
}

#[test]
fn truncated_fnv1a64_never_equals_full_one() {
    let short: Digest = "fnv1a64:a430d846".parse().expect("valid");
    let full: Digest = "fnv1a64:a430d846807efeab".parse().expect("valid");
    assert_ne!(short, full);
}

#[test]
fn empty_and_malformed_inputs_are_refused() {
    assert!("".parse::<Digest>().is_err());
    assert!("sha256:".parse::<Digest>().is_err());
    assert!(":a430d846".parse::<Digest>().is_err());
    assert!("sha256:a430d846:nope".parse::<Digest>().is_err());
}
