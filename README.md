# c2v — Bit Cloud Labs C2 ↔ Vehicle contract library

Standalone, **robot-agnostic** shared library for the `c2v` contract: protos, the
CCP-1 CoT profile (encode/decode), the CTP-1 canonical tasking payload, tasking
key v2, the ID scheme, `content_sha256`, and the `lapris_json` parity path.
Consumed by Poseidon C2 (Kotlin) and Lapris (Rust); other Bit Cloud robots too.

**License: proprietary, license TBD.** In-house / private to Bit Cloud Labs; the
license will be decided later (bit cloud, 2026-11-28). There is intentionally no
`LICENSE` file yet. Do not publish to public registries (crates.io, Maven Central,
npm). No third-party code is vendored without a license check.

Contract spec (source of truth): `c2-vehicle-interface.md` v1.0-draft.5.

## Layout
- `proto/c2v/v1/*.proto` — wire messages (envelope, origin, capability, mission_upload, command, ack). Proto-only tag for Lapris M1-A DTOs.
- `schema/cot/c2v-ext-1.xsd` — `__c2v` extension schema (structure).
- `rust/c2v/` — the Rust crate (types, CCP-1, CTP-1, tasking key, ids, lapris_json).
- `kotlin/` — the Kotlin/JVM module (same behavior, bit-identical bytes).
- `vectors/` — golden vectors (`cot-ccp1`, `tak-tasking-key/v2`, `payload-parity/v1`) + `MANIFEST.json`.
- `spec/` — normative prose pointers.

## Status (M0)
- Rust crate and Kotlin module both implemented and **pass the same golden vectors
  bit-for-bit** (§8.6.1): CCP-1 encoder bytes, CTP-1 text, `payload_sha256`,
  `tasking_key`.
- pbandk/prost codegen of `proto/` is not wired yet; the proto files are the
  authored contract and the proto-only tag. CoT/CTP/keys do not depend on it.
- NFC: the JVM module uses `java.text.Normalizer`; the KMP `commonMain` artifact
  must ship pinned NFC tables (§8.6) — tracked, not yet done.

## Build & test
```
cd rust && cargo test
cd kotlin && gradle test   # JVM 21
```
