# Ganglion 2.6.0 compatibility fixtures

Written by Ganglion 2.6.0 (commit `56b2f27`, ed25519-dalek 2) and checked by
`tests/compat_v2_6_0.rs`, so later crypto upgrades must keep reading them.

**The key here is a throwaway test identity**, generated only for these
fixtures. It is not used anywhere else; never trust it.

| File | Produced by (2.6.0) |
|---|---|
| `identity.key` | `gang identity generate` |
| `peer_id.txt` | `gang identity show` |
| `fixture.wasm` | a placeholder component (any bytes can be signed) |
| `fixture.manifest.cbor` | `gang sign fixture.wasm --key identity.key --name fixture-tool --version 1.0.0 --capabilities diagnostics` |
| `trusted_peers.json` | `TrustStore::save` with this identity added as `fixture-operator` |
| `public_key.bin` | `Keypair::public_key().to_bytes()` |
| `message.sig` | `Keypair::sign(b"ganglion 2.6.0 compatibility fixture")` |
