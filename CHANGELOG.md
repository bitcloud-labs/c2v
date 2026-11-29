# Changelog

## [1.0.0-alpha.0] — 2026-11-29 (M0 groundwork)
- Rust crate `c2v`: types, CCP-1 CoT encode/decode (b-m-r routes, t-x-c2v-task),
  CTP-1 canonical payload, tasking key v2, ID scheme (CMD-/MSN-/TAK-/TAKM-),
  `content_sha256`, `lapris_json` decode, NormalizedPlan parity.
- Kotlin/JVM module `io.bitcloud.c2v`: same behavior; passes the same golden
  vectors bit-for-bit (§8.6.1).
- Golden vectors: `cot-ccp1`, `tak-tasking-key/v2` (synthetic b-m-r), `payload-parity/v1`.
- Proto contract `proto/c2v/v1` with draft.5 deltas: split mission/command payload
  formats, fast-path capability fields, RATE_LIMITED, SAFETY_FAST_PATH.
- Tags: `c2v-proto-v0.1.0` (proto only), `c2v-cot-v1.0.0-alpha.0` (code + vectors).
