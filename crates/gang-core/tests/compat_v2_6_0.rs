//! Byte compatibility with identities, trust stores and signed manifests
//! written by Ganglion 2.6.0 (ed25519-dalek 2).
//!
//! The fixtures in `tests/fixtures/v2.6.0/` were produced by the 2.6.0 code
//! (see the README there). Every operator, robot and signed component in the
//! field depends on these loading and verifying unchanged after a crypto
//! dependency upgrade.

use gang_core::identity::{Keypair, PeerId};
use gang_core::manifest::{SignedManifest, TrustStore};
use std::path::{Path, PathBuf};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/v2.6.0")
        .join(name)
}

fn read(name: &str) -> Vec<u8> {
    std::fs::read(fixture(name)).unwrap()
}

/// The 2.6.0 identity key, loaded from a private copy (`Keypair::load`
/// tightens the file mode, which must not touch the checked-in fixture).
fn identity() -> (Keypair, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let key = dir.path().join("identity.key");
    std::fs::copy(fixture("identity.key"), &key).unwrap();
    (Keypair::load(&key).unwrap(), dir)
}

fn peer_id() -> PeerId {
    PeerId::parse(String::from_utf8(read("peer_id.txt")).unwrap().trim()).unwrap()
}

#[test]
fn identity_key_derives_the_same_public_key_and_peer_id() {
    let (kp, _dir) = identity();
    assert_eq!(
        kp.public_key().to_bytes().as_slice(),
        read("public_key.bin")
    );
    assert_eq!(kp.peer_id(), peer_id());
}

#[test]
fn signatures_are_byte_identical_and_verify_both_ways() {
    let (kp, _dir) = identity();
    let message = b"ganglion 2.6.0 compatibility fixture";

    // Ed25519 signing is deterministic: the same key and message must give
    // the exact signature 2.6.0 produced.
    let sig = kp.sign(message);
    assert_eq!(sig.to_bytes().as_slice(), read("message.sig"));

    // And the 2.6.0 signature verifies under the current code.
    let old: [u8; 64] = read("message.sig").try_into().unwrap();
    let old = ed25519_dalek::Signature::from_bytes(&old);
    assert!(Keypair::verify(&kp.public_key(), message, &old));
    assert!(!Keypair::verify(&kp.public_key(), b"tampered", &old));
}

#[test]
fn trust_store_loads_and_trusts_the_peer() {
    let store = TrustStore::load(&fixture("trusted_peers.json")).unwrap();
    assert!(store.is_trusted(&peer_id()));
    assert_eq!(
        store.get_public_key(&peer_id()),
        Some(&read("public_key.bin")[..])
    );
}

#[test]
fn signed_manifest_verifies_and_re_signs_identically() {
    let signed = SignedManifest::from_cbor(&read("fixture.manifest.cbor")).unwrap();
    let manifest = signed.verify_with_component(&read("fixture.wasm")).unwrap();
    assert_eq!(manifest.name, "fixture-tool");
    assert_eq!(manifest.version, "1.0.0");
    assert_eq!(manifest.author_peer_id, peer_id());

    // Signing the same manifest again with the same key gives the same bytes.
    let (kp, _dir) = identity();
    let again = SignedManifest::sign(&manifest, &kp).unwrap();
    assert_eq!(again.to_cbor().unwrap(), read("fixture.manifest.cbor"));
}
