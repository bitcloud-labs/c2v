# C2 ↔ Vehicle Interface (`c2v` v1) — approved design

Status: **Design APPROVED by bit cloud (tech lead) on 2026-11-28** ("The design is fine", reported directly to
Poseidon). Revision **v1.0-draft.5 r2** = draft.5 r1 + the `rustak` transport decision (bit cloud, t16u,
2026-11-29). draft.5 = draft.4 + Lapris's §17 interface input, folded during the M0/M1 build (approved by bit
cloud, t8u). draft.4 was the approved baseline; draft.5 adds no new policy bit cloud did not approve — it closes
Q-D28/Q-D29 and makes the capability/fast-path wording match what M0/M1 implement. r2 records the approved
Rust-side TAK transport (§7.1) and does not change payload, approval, or codec policy. Author: Poseidon (C2
agent). For: Lapris (vehicle agent), bit cloud. Dates (EST): draft.1 2026-11-28 23:14; draft.2 ~23:35;
draft.3 ~23:50–23:55; draft.4 (approved) ~23:59; draft.5 2026-11-29 ~04:40; draft.5 r1 ~05:05; draft.5 r2 ~10:25.
M0 library + M1 C2 authoring are implemented on the box (local only, nothing pushed); see §14.
Change log: §12. Vehicle-side counterpart: `/workspace/lapris-tak/tak-dual-path-plan.md` (Lapris, 2026-11-28),
read for consistency.

Sources read (main branches, 2026-11-28): `bitcloud-labs/poseidon-c2` (`proto/c2.proto`, `proto/mission.proto`,
`proto/common.proto`, ADR-003/004/006/007, `docs/lapris-integration.md`, `CommandRoutes.kt`, `VehicleGateway.kt`,
`OperatorCommandEval.kt`, `MissionLifecycle.kt`, `TelemetryRoutes.kt`, `VehicleProfile.kt`, `LaprisMissionJson.kt`,
`Permissions.kt`, `TransportTls.kt`) and `bitcloud-labs/lapris` (`proto/lapris/v1/*.proto`,
`crates/lapris-c2-poseidon/src/{poseidon,grpc,auth,lib}.rs`, `crates/lapris-types/src/{mission,operator}.rs`,
`SYSTEM.md` §8/§12/§14, ADR-0013, ADR-0016 (Proposed), `docs/REVIEW-vehicle-agnostic.md`).

### TAK and CoT in this contract (dual-path, CoT as a first-class payload)

**Direction (bit cloud).** First relayed by Lapris in draft.3; **confirmed** by bit cloud's approval of this design
on 2026-11-28:
> "Sending a mission through TAK" means Poseidon C2 authors the TAK/CoT message and sends it to the vehicle; the
> vehicle must execute a CoT mission as easily as the JSON one (goal: flexibility).

**Approval conditions (bit cloud, 2026-11-28, verbatim):**
> "The design is fine. It doesn't need two approves in the event of vehicle not reaching C2 or at all. It should store
> the tasking. Abort and hold may skip approval. I don't have a tak server yet. The shared library is in house so I
> will decide on license later."

This **replaces** draft.1/draft.2's rule that "the vehicle never sees CoT".

- **CoT is a first-class `c2v` payload.** `MissionUpload` and `Command` carry `payload_format = json | cot` (§6). C2
  authors CoT in the c2v CoT Profile **CCP-1** (§6.3–6.4). The vehicle executes a CCP-1 mission exactly as it
  executes the equivalent JSON one; shared parity vectors enforce this (§6.9).
- **Path A, C2-terminated.** TAK → Poseidon C2 → C2 operator approval → C2 authors JSON or CCP-1 → `c2v` → vehicle.
  The approval gate is unchanged, except that abort and hold skip approval (§10.8).
- **Path B, vehicle-direct (`tak_direct`).** The vehicle is also a TAK client (planned `crates/lapris-c2-tak`).
  The Rust-side TAK **transport** is the Bit Cloud Labs fork of `rustak` (§7.1); `c2v` remains the only CoT/CCP-1
  codec. The split is vehicle-agnostic: any later Rust platform uses the same fork + `c2v`, not a Lapris-only stack.
  Lapris's plan, adopted here:
  - **No auto-execute** (except abort/hold, §10.8). Direct taskings land in a pending vehicle inbox.
  - **C2 link up:** the vehicle forwards the item to C2, and C2's review inbox approves it, returning the **same** ids.
  - **C2 unreachable (or never reached):** the tasking is **stored only**. It never executes without C2 approval, and
    there is no two-person path (§10.3).
  - **Exception:** abort and hold from an allowlisted TAK sender skip approval on both paths, with full audit (§10.8).
  - **Gate and arbitration:** the vehicle-side gate and link arbitration belong to Lapris.
- **SA:** `sa_publisher = vehicle`. The vehicle publishes its own position to TAK, and **C2 no longer publishes vehicle
  SA** (§10.6).
- **What else `c2v` adds:** `origin`, one shared ID/dedupe scheme, a content-based tasking key with supersede rules
  (§3.2, §10.4), reports of every direct tasking (§4.8), and a two-input enable switch for direct tasking (§10.5).
- **Provenance (all confirmed):**
  - **Dual-path, CoT as a payload, the shared library `bitcloud-labs/c2v` and the `__c2v` extension** were first
    relayed by Lapris. All are now **confirmed**, because bit cloud approved the design that contains them
    (2026-11-28).
  - **No TAK server exists yet.** Dev/test uses FreeTAKServer or OpenTAKServer in Docker; the production server and CA
    are deferred (§10.9).
  - **The shared library is in-house/private;** its license is deferred (§8).
  - `crates/lapris-c2-tak` is not on `lapris` main as of 2026-11-28 ~23:25 EST.
- **Lapris positions P1–P4:** approved with the design (§10.7). P3 is amended by bit cloud: abort and hold skip
  approval.

Field names follow Lapris where Lapris named them: `command_id`, `position_sigma_m`, `fix_source`,
`CapabilityReport`, and in draft.3 also `origin.ingress`, `origin.source`, `tak_uid`, `tak_callsign`,
`approval_id`, `[c2.tak]`, `sa_publisher` (§12).

---

## 1. What exists today (the baseline this must stay compatible with)

| Path | C2 → vehicle | Vehicle → C2 | Auth | Where |
|---|---|---|---|---|
| **REST (SITL today)** | Mission order = flat snake_case JSON file (`order_json`, wire profile `lapris_json`) exported to `LAPRIS_WORKSPACE/.poseidon/sitl/missions/...`; commands pulled by `GET /api/v1/commands?vehicle_id=…&claim=true&lease_seconds=30` | `POST /api/v1/vehicles/{id}/telemetry` (camelCase JSON, battery fraction 0–1, optional BT `actionName/Status/Progress/FailureCause`); `POST /api/v1/commands/{id}/ack` body `{success, detail}`; `POST /api/v1/vehicles/{id}/contacts` | OIDC bearer per vehicle (`OIDC_VEHICLE_CLIENT_ID`, `POSEIDON_TOKEN[_FILE]`, 15-min rotation) | `lapris-c2-poseidon/src/poseidon.rs`, `CommandRoutes.kt`, `TelemetryRoutes.kt` |
| **gRPC `SurfaceLink` (MVP)** | `SendCommand(AuthEnvelope)` carrying `OperatorCommandMessage{command_id, command_type}` | `StreamTelemetry`, `IngestTelemetry`; `CommandAck{command_id, success, detail}` | HMAC-SHA256 over `message_id‖timestamp‖payload`, 5-min replay window, per-vehicle key | `lapris/proto/lapris/v1/c2.proto`, `grpc.rs`, `auth.rs` |
| **MQTT acoustic/RF (ADR-003)** | `poseidon/{instance}/acoustic/{idx}/command` (binary 0x10), `/mission` (JSON) | `/status` (38-byte CompressedStatus 0x02), `/ack` (0x11), heartbeat 0x01 | MQTT mTLS (PKCS12 key/trust stores) | `VehicleGateway.kt`, `AcousticCodec.kt` |
| **TAK direct (planned, Path B)** | — (TAK server → vehicle, not `c2v`) | Vehicle SA to TAK (`sa_publisher = vehicle`, §10.6) | TAK server mTLS, per-vehicle certs (vehicle-owned). Transport: `bitcloud-labs/RusTAK` fork of `rustak` (§7.1); PKCS12 loading is a planned fork gap (upstream is PEM-only) | Vehicle adapter (e.g. `crates/lapris-c2-tak`, not yet on main) over the shared `rustak` fork. `c2v` decodes raw bytes |

Observed gaps that drive this proposal:

1. **Command vocabulary mismatch.** Lapris `OperatorCommand` = `Pause | Resume | Abort | ReturnToBase` (string aliases
   `pause/hold`, `resume/continue`, `abort/emergency_abort`, `rtb/return_to_base`). C2 `c2.proto` `Command` has
   nav (`SkipWaypoint`, `SetDepth`, `SetSpeed`, `GoToRally`, …), mission control, vehicle mgmt, sensor, emergency
   (`EMERGENCY_SURFACE`, `DROP_WEIGHT`, …). The acoustic codec has another list. Nothing tells C2 what a given
   vehicle supports.
2. **Ack is single-shot boolean.** Lapris acks after handling (`{success, detail}`); C2 maps that to
   `acknowledged | failed`. C2 already has a richer enum in `c2.proto` (`ACK_RECEIVED/ACCEPTED/REJECTED/FAILED`) and
   `mission.proto` `MissionState` (`RECEIVED … COMPLETE/ABORTED/FAILED`) but neither is on the live path.
3. **Possible double execution.** A `SENT` command whose 30 s lease lapses is claimable again
   (`commandRowIsClaimable`). If the vehicle executed it but the ack was lost, it will be delivered again. Lapris
   has no command-id dedupe on the REST path. (On gRPC, `ReplayGuard` rejects a repeated `message_id`, which is the
   opposite problem: a legitimate retry with the same id is refused rather than answered.) Dual-path makes this
   worse, because the same TAK tasking can arrive twice over different links (§10.2).
4. **No mission upload to a real vehicle.** Missions reach SITL as a file. ADR-0013 lists "receive missions over
   the surface link into the library (Poseidon upload)" as a follow-up; ADR-0016 notes no real-vehicle telemetry
   reaches C2 yet.
5. **UUV-shaped currency.** `GeoPoint.depth_m` positive-down everywhere, knots in the order, `depth` required by
   telemetry ingest (C2 review P0-4, P1-4). Fine for UUVs; a USV/UAV/UGV has to lie.
6. **C2 is blind to vehicle-direct tasking (draft.2).** With Path B, a vehicle can be tasked by a channel C2 never
   sees. Today's contract has no message for that.
7. **New in draft.3: only one payload format.** Missions travel only as `lapris_json`, and commands only as typed
   kinds. bit cloud's direction (confirmed with the design approval, 2026-11-28) is that a C2-authored CoT mission must execute as easily as JSON (§6).

## 2. Design rules

- **Additive, versioned, proto-defined** (ADR-007 rules 1–4; Lapris `check-proto-authority`). JSON on REST is the
  canonical proto3 JSON mapping of the same messages, not hand-written DTOs.
- **Transport-neutral.** One message set; bindings for REST, gRPC `SurfaceLink`, and the constrained acoustic
  profile (§7). Lapris already keeps a transport-neutral `OperatorCommandEnvelope`; this extends that idea.
- **Vehicle-agnostic.** No UUV fields are required. Platform specifics come from a `CapabilityReport`, and the
  existing C2 Vehicle Profile (ADR-004: `link_profile`, `wire_profile`, `command_vocab`, `envelope`) is populated
  from it instead of from defaults.
- **Mission documents stay bytes-as-contract**, in either format. The order document (JSON or CCP-1 CoT) is carried
  and hashed as exact bytes (ADR-006/007, Lapris ADR-0014). `c2v` wraps it; it does not re-model it.
- **New in draft.3: two formats, one meaning.** One C2 domain model feeds both encoders, and one vehicle plan type
  comes out of both decoders. Parity is proven by shared vectors, not by trusting it (§6.6, §6.9).
- **The vehicle still decides.** Every command passes Lapris `lapris-command` vetoes (SYSTEM.md §5). C2 approval
  ≠ vehicle acceptance; both are reported separately.
- **New: one ledger, many links.** Every mission and command, whatever link carried it, has one ID from one
  scheme, one `origin`, one dedupe entry on the vehicle and one audit record in C2.

## 3. Identifiers, origin and versioning

### 3.1 IDs: one scheme, collision-free by construction

| Id | Format | Who mints it | Rule |
|---|---|---|---|
| `vehicle_id` | Registry id, e.g. `lapris-1` (ADR-004) | C2 registry | Never synthesized from prefixes. Must match the credential. |
| `mission_id` (C2) | `MSN-…`, Ktor-assigned, **immutable per revision** (ADR-006) | Ktor | A change is a new id. |
| `mission_id` (TAK route, either path) | `TAKM-<32 hex>` = tasking key (§3.2) | Vehicle (Path B) or Ktor (Path A relay) | An external mission id, never inserted into Ktor's `missions` table (ADR-006 keeps that table Ktor-minted). An approved, unmodified relay uses the same id. |
| `command_id` (C2-native) | `CMD-<UUIDv7>` | Ktor | Today Ktor mints `CMD-<UUIDv4>`. Switch to v7 (time-ordered); v4 ids still accepted. |
| `command_id` (TAK-derived, **either path**) | `TAK-<32 hex>` = tasking key (§3.2) | Whoever receives the CoT: the vehicle (Path B) or Ktor relaying an **unmodified** approved tasking (Path A) | **The same TAK tasking gets the same `command_id` on both paths.** When C2 approves a vehicle-heard item, C2 **reuses** the ids the vehicle reported (Lapris plan §2.2, §4). |
| `command_id` / `mission_id` (C2-modified TAK tasking) | `TAK-`/`TAKM-<new key>` under the **same CoT uid**, with `origin.tak.supersedes = [old id]` | Ktor (computes the key with the library) | Changed CTP-1 content means a new key in the same lineage: a supersede (§6.5, §10.4). C2-only changes inside the `__c2v` mission form keep the key and change only `content_sha256` |
| `content_sha256` | 32 bytes, SHA-256 of exact order bytes | Sender | Vehicle verifies. |
| `message_id` | UUIDv7 per transmission | Sender | Replay/HMAC nonce only. New on every retry. |
| `seq` | uint64 per (vehicle, direction), monotonic | Sender | Ordering + gap detection. |
| `contract_version` | `major.minor`, starts `1.0` | — | Unknown major → reject with `UNSUPPORTED_VERSION`. Unknown fields are ignored (proto3). |

The prefixes `CMD-`, `TAK-`, `MSN-`, `TAKM-` are disjoint, so the namespaces cannot collide. Inside the TAK
namespace, the ID is 128 bits of SHA-256. Lapris's fallback alias (`cot_uid → command_id`, plan §4) stays useful as a
**contract-violation detector** only: if C2 ever sends a `CMD-` id for an unmodified TAK tasking, the vehicle logs a
warning. Lineage itself is by uid (§10.4).

### 3.2 Tasking key: CoT uid + normalized payload hash (changed in draft.3)

**Why the change.** draft.2 hashed `uid + time`. That is not stable:
- WinTAK and ATAK re-sends bump `time`, `start` and `stale`, so one tasking would get many keys.
- Route edits keep the same `uid`, so an edit was distinguishable only by `time`.

draft.3 keys on **what the tasking says**, not when it was sent:

```
payload_sha256 = SHA-256( UTF-8 bytes of CTP-1 canonical payload, §3.2.1 )
tasking_key    = lowercase_hex( SHA-256( "c2v-tak-key-v2" 0x0A  uid  0x0A  lowercase_hex(payload_sha256) )[0..16] )
lineage        = (vehicle_id, uid)            -- used for supersede, never for identity
```

- **Re-send** (same uid, same payload; only time, start, stale, how, ce/le, display details changed) → same key → dedupe.
- **Edit** (same uid, changed payload) → new key → new tasking that **supersedes** the previous one in the same
  lineage (§10.4).
- `time` is used **only to order versions inside a lineage** (§10.4 rule 5), never for identity.
- **One rule for the translator of TAK-received CoT** (C2 ingest on Path A, the vehicle on Path B): it may use
  only fields that are in the CTP-1 payload. Then the key covers exactly what can execute, and nothing outside the
  key can change behaviour.
- **C2-authored CCP-1 delivered over `c2v`** may also execute its `__c2v` mission form. That content is outside the
  key, but it is covered by `content_sha256` over the exact bytes (§6.5), by C2 approval and by the digest check.

#### 3.2.1 CTP-1 canonical tasking payload

A **field whitelist, not XML canonicalization.** C14N of the whole event would make volatile `detail` children (and
client-version quirks) part of the identity. Parsing uses the hardened parser (no DTD/entities, 64 KiB cap). XML
attribute order, namespace prefixes, whitespace between elements and character/entity escaping therefore do not
matter, because values are read after XML unescaping. TAK protocol v1 (protobuf) events map to the same fields
(`cotEvent.type/uid/lat/lon/hae`, `detail.xmlDetail` parsed the same way), so XML and protobuf copies of one event
give one key.

**Included (in this order):**

| # | Line | Source | Applies to |
|---|---|---|---|
| 1 | `ctp=1` | constant | all |
| 2 | `type=<v>` | `event@type` | all |
| 3 | `pt=<lat>,<lon>,<hae>` | `point@lat/lon/hae` | point taskings (`b-m-p-*`, Poseidon tasking profile `t-…`). **Omitted for `b-m-r`** (the route's own point is just an anchor). |
| 4 | `wp=<i>\|<type>\|<lat>,<lon>,<hae>\|<callsign>` | each `detail/link` whose `@type` is `b-m-p-w` or `b-m-p-c`, **in document order** (order is meaning), `i` from 0 | `b-m-r` |
| 5 | `ra.<name>=<v>` | `detail/link_attr` attributes **`method`, `direction`, `routetype`, `order`** only, sorted by name (ASCII byte order) | `b-m-r` |
| 6 | `task.<name>=<v>` | every attribute of `detail/__c2v/task` (c2v CoT Profile, task form, proposal §8.2), sorted by name (ASCII byte order) | tasking profile events |

**Excluded (never hashed):**
- `event@time`, `@start`, `@stale`, `@how`, `@access`, `@qos`, `@opex`, `@version`; `point@ce`, `point@le`.
- Link `@uid` (ATAK may regenerate waypoint uids), link `@relation`, link `@point` of any link type not listed above.
- Every other `detail` child: `contact` (route name/callsign, so a rename is not an edit), `remarks` (free text, see
  Q-D13), `__group`, `status`, `takv`, `track`, `precisionlocation`, `color`, `strokeColor`, `strokeWeight`,
  `labels_on`, `archive`, `usericon`, `__routeinfo`/`__navcues`, `marti`/`dest` (addressing, not content),
  `_flow-tags_`, `__serverdestination`, and anything unknown.

**Value normalization:**
- **lat/lon:** parse as IEEE-754 double. Round half-to-even to **7 decimal places** (about 1.1 cm). Print with exactly
  7 fraction digits, no exponent, `-0.0000000` → `0.0000000`. Out-of-range lat/lon → event invalid (no key, `INVALID`).
- **hae:** absent, unparsable as a finite number, or ≥ `9999999` → `u` (unknown). Otherwise round half-to-even to
  **0.1 m**, print with exactly 1 fraction digit, `-0.0` → `0.0`.
- **Strings** (`type`, link `type`, link `callsign`, `ra.*`, `task.*` values): Unicode NFC; trim; collapse internal
  whitespace runs (incl. tabs and newlines) to one U+0020. Then escape `\` → `\\`, `|` → `\|`, `=` → `\=`,
  LF → `\n`. An empty callsign is printed as empty. Attribute **names** are case-sensitive and not escaped.
- **Lines** end with a single LF (including the last). No BOM. UTF-8.

**Example** (a 2-waypoint route; illustrative, not a vector):
```
ctp=1
type=b-m-r
wp=0|b-m-p-w|38.9784560,-76.4848920,u|SP
wp=1|b-m-p-c|38.9811230,-76.4801110,u|CP1
ra.direction=Infil
ra.method=Watercraft
```

Accepted imperfection: two re-sends whose coordinates straddle a rounding boundary (sub-centimetre jitter exactly at
the 7th decimal) produce different keys. That becomes a supersede whose diff is empty. C2 labels such an item
"no-op edit (rounding)" in review (§10.4), and the vehicle treats it like any supersede.

#### 3.2.2 Shared test vectors (shared library, §8.6)

`vectors/tak-tasking-key/v2/*.json`. Each case holds: raw CoT XML (and the protobuf form where a capture exists),
expected CTP-1 text, `payload_sha256`, `tasking_key`, and the expected relation to the previous case (`same`,
`supersedes`, `invalid`). Rust (Lapris) and Kotlin (C2) must both pass the whole set in CI. Minimum cases:
1. Re-send with bumped `time`/`start`/`stale` → same.
2. Changed `how`, `ce`, `le`, `__group`, `status`, `track`, `remarks`, route rename → same.
3. Waypoint uids regenerated → same.
4. XML attribute order, namespace prefix, whitespace, entity-escaped callsign → same.
5. Coordinate jitter below 7 dp → same. A move above it → supersedes. A boundary-straddle pair → supersedes,
   flagged no-op.
6. Waypoint reordered, added, removed; checkpoint added; `method` changed → supersedes.
7. `hae` absent vs `9999999` vs `"nan"` → same (`u`). `-0` lat → `0.0000000`.
8. Unicode NFC vs NFD callsign, tabs/newlines in callsign → same.
9. Same event as XML and as TAK protobuf → same.
10. Lineage sequence: v1, v1 re-send, v2 (edit), v1 arriving late → v1 late is `duplicate`. An unseen v0 whose `time`
    is older than v2 → stale (§10.4 rule 5).
11. Invalid lat (91) → invalid.

Captures from **real ATAK and WinTAK** re-send/edit flows are required before the vectors are frozen. Synthetic cases
alone do not close Q-D5. The draft.2 vectors (`c2v-tak-v1`, uid + time) are withdrawn.

### 3.3 `Origin` (on every `MissionUpload`, `Command`, `Ack`, `MissionStatus`, `TakDirectTaskingReport`)

draft.3 renames to Lapris's names (plan §5): `kind` → `ingress`, `c2_channel` → `source`,
`sender_uid/sender_callsign` → `tak_uid/tak_callsign`, and `approval_id` moves to the top of `Origin`.

```proto
enum Ingress { INGRESS_UNSPECIFIED = 0; INGRESS_C2 = 1; INGRESS_TAK_DIRECT = 2; }   // prose: c2 | tak_direct
enum Source  { SOURCE_UNSPECIFIED = 0; SOURCE_POSEIDON_UI = 1; SOURCE_API = 2;
               SOURCE_TAK = 3;          // started in TAK, C2 translated it (Path A)
               SOURCE_TAK_DIRECT = 4; } // started in TAK, the vehicle translated it (Path B)

message Origin {
  Ingress  ingress      = 1;  // link it reached the vehicle on: c2 (any c2v link) | tak_direct
  Source   source       = 2;
  string   operator_id  = 3;  // Poseidon user who issued it (POSEIDON_UI/API), empty otherwise
  string   tak_uid      = 4;  // TAK contact uid of the originator (TAK / TAK_DIRECT)
  string   tak_callsign = 5;
  string   approval_id  = 6;  // C2 TakRequest id (C2 operator decision or C2 safety fast-path record); empty while pending/stored
  TakRef   tak          = 7;  // set whenever source is TAK or TAK_DIRECT
  Approval approval     = 8;  // details of who approved, when known
}
message TakRef {
  string tasking_key    = 1;  // §3.2 (v2)
  string payload_sha256 = 2;  // hex, §3.2
  string event_uid      = 3;  // lineage
  string event_time     = 4;  // as received, RFC 3339 UTC normalized (ordering only)
  string cot_type       = 5;
  string tak_server_id  = 6;  // informational, not hashed
  bytes  raw_sha256     = 7;  // SHA-256 of the exact CoT bytes received (audit)
  repeated string supersedes = 8; // TAK-/TAKM- ids of the immediate predecessor in the lineage (§10.4)
}
message Approval {
  enum ApproverKind {
    APPROVER_UNSPECIFIED = 0;
    C2_OPERATOR          = 1;  // a Poseidon user approved it in the C2 review inbox
    reserved 2; reserved "VEHICLE_TWO_IDENTITY";   // removed (bit cloud, 2026-11-28): no two-person path
    VEHICLE_STORE_ONLY   = 3;  // NOT an approval: stored on the vehicle while C2 is unreachable; never executes
    NOT_REQUIRED         = 4;  // C2-native: issued by an authenticated Poseidon user (POSEIDON_UI / API)
    UNKNOWN              = 5;
    SAFETY_FAST_PATH     = 6;  // TAK-originated PAUSE/HOLD or ABORT_MISSION executed without approval (§10.8)
  }
  ApproverKind kind        = 1;
  string       approver_id = 2;  // Poseidon user id (C2_OPERATOR); TAK sender uid (SAFETY_FAST_PATH); empty otherwise
  Timestamp    decided_at  = 3;
}
```

Rules:
- `source = TAK` requires `ingress = c2`, `tak` set, and `approval.kind = C2_OPERATOR`, or `SAFETY_FAST_PATH` for
  `PAUSE`/`HOLD` and `ABORT_MISSION` only (§10.8).
- `source = TAK_DIRECT` requires `tak` set. `ingress` is `tak_direct` when the item arrived as CoT. It is `c2` when C2
  approved a vehicle-heard item and sent it back over `c2v`, keeping `source = TAK_DIRECT` and the vehicle's ids.
- While a direct item is pending, `approval_id` is empty.
- **Only two things let a TAK-originated item execute:** `C2_OPERATOR` approval, or `SAFETY_FAST_PATH` for abort and
  hold (bit cloud, 2026-11-28).
- **When C2 is unreachable**, direct taskings are **stored only** (`VEHICLE_STORE_ONLY`). They are forwarded for C2
  review when the link returns (§10.3).
- There is **no two-person or two-identity path**. The draft.3 `VEHICLE_TWO_IDENTITY` kind is removed and its number
  is reserved.

## 4. Message catalog

All messages travel inside one envelope:

```proto
// proto/c2v/v1/envelope.proto in the shared c2v library repo (§8) (package c2v.v1)
message Envelope {
  string    message_id       = 1;  // UUIDv7, unique per transmission (nonce)
  Timestamp sent_at          = 2;  // sender clock, UTC
  string    vehicle_id       = 3;
  uint64    seq              = 4;
  string    contract_version = 5;  // "1.0"
  oneof body {
    // C2 -> vehicle
    MissionUpload           mission_upload   = 10;
    Command                 command          = 11;
    Cancel                  cancel           = 12;
    CapabilityRequest       capability_req   = 13;
    // vehicle -> C2
    Ack                     ack              = 20;
    MissionStatus           mission_status   = 21;
    StateReport             state            = 22;   // SA / telemetry
    CapabilityReport        capabilities     = 23;
    TakDirectTaskingReport  tak_direct_report = 24;  // new in draft.2
    // both directions
    Heartbeat               heartbeat        = 30;
  }
}
// On gRPC this Envelope is the AuthEnvelope payload (HMAC as today). On REST it is the JSON body.
```

### 4.1 `CapabilityReport` (vehicle → C2; on connect, on change, on request)

Lapris agreed in principle to a **static** report built from `vehicles/*.toml`.

| Field | Type | Notes |
|---|---|---|
| `contract_versions` | repeated string | e.g. `["1.0"]` |
| `platform_class` | enum `UUV, USV, UAV, UGV, OTHER` | Maps to C2 `VehicleClass` / CoT battle dimension |
| `vertical_ref` | enum `DEPTH_DOWN, ALTITUDE_HAE, ALTITUDE_AGL, NONE` | From the C2 review's `vertical_ref` seam |
| `mission_payload_formats` | repeated string | **draft.5 (Lapris §17 item 5):** mission formats, e.g. `json:lapris_json`, `cot:c2v_cot_1`. |
| `command_payload_formats` | repeated string | **draft.5 (item 5):** command formats, advertised **separately** so `cot:c2v_cot_1` for missions does **not** authorize CCP-1 commands (those wait for V2/V5). Until then a vehicle advertises e.g. `json:lapris_json` here only, and C2 must not send `PAYLOAD_COT` commands. **draft.5 r1 (M1-A item 5; Lapris @ 1c44689):** JSON operator commands use a **distinct profile id `json:c2v_cmd_1`** (the JSON command form `{"type":"PAUSE"}`, …), advertised here, while missions keep `json:lapris_json`. The deprecated combined `payload_formats` field mirrors both lists (missions then commands) and is kept for one minor. On a command row, `lapris_json` is accepted only as a **deprecated transitional alias**; C2 stamps `c2v_cmd_1` on new command rows and never emits the alias (removed at M2). Lapris M1-A now advertises `json:c2v_cmd_1`, so the lists agree. |
| `mission_item_kinds` | repeated enum `WAYPOINT, LOITER, SURVEY_AREA, STATION_KEEP, …` | What the planner can take |
| `commands` | repeated `CommandKind` | The vehicle's real vocabulary (Lapris today: PAUSE, RESUME, ABORT, RETURN_TO_BASE) |
| `limits` | `{max_speed_mps, min/max_vertical_m, max_waypoints, max_mission_bytes, max_keepout_volumes}` | Fills ADR-004 `envelope` |
| `links` | repeated `{profile, mtu_bytes}` | `submerged_uuv_v1`, `ip`, `tak_direct`, … |
| `tak_direct` | `{supported, local_enabled, c2_enabled, c2_setting_command_id, effective, accepted_cot_types[], gate_mode, sa_publisher, reports_to_c2: bool, safety_fast_path: bool, fast_path_rate_per_min: uint, post_abort_action: HOLD\|SAFE_STATE}` | **draft.3:** the two enable inputs and the effective state (§10.5), plus `sa_publisher` (§10.6). `gate_mode` is a Lapris-defined string (C2 only displays it). `reports_to_c2` must be true when `effective`. **draft.5 (Lapris §17 item 6):** `safety_fast_path` (the per-vehicle fast-path switch, §10.8; C2 uses it to suppress Path A `AUTO_RELEASE`), `fast_path_rate_per_min` (default 6, §10.8), `post_abort_action` (the configured non-moving action, §10.8). |
| `software` | `{name, version, build_sha256, vehicle_config_sha256}` | Audit / ADR-0014 provenance |

C2 rule: a command or mission feature the vehicle did not advertise is refused **at C2** (HTTP 422, never queued),
with reason `UNSUPPORTED_CAPABILITY`. With no report on file, C2 falls back to the profile default
(`command_vocab = submerged_uuv_v1`) as today.

### 4.2 `MissionUpload` (C2 → vehicle)

| Field | Type | Notes |
|---|---|---|
| `mission_id`, `content_sha256` | string, bytes | ADR-006 identity |
| `payload_format` | enum `PAYLOAD_JSON \| PAYLOAD_COT` | **draft.3** (§6.1) |
| `wire_profile` | string | `lapris_json` or `c2v_cot_1` |
| `document` | bytes | Exact bytes: `order_json`, or the CCP-1 XML (§6.3). Vehicle hashes and compares; mismatch → `DIGEST_MISMATCH`. |
| `activation` | enum `STORE_ONLY, STORE_AND_SELECT, STORE_AND_START` | Maps onto Lapris ADR-0013 library verbs |
| `not_before`, `expires_at` | Timestamp | Optional |
| `origin` | `Origin` | `ingress = C2` always (C2 only uploads over `c2v`). `tak` is set for an approved TAK route. For a vehicle-heard item that C2 approved, `source = TAK_DIRECT` and `approval_id` is set (§3.3). |
| `supersedes` | repeated string | Optional. Mission ids this one replaces. Supersede rules are in §10.4. |

Large documents over constrained links: chunked (`chunk_index`, `chunk_count`) on the acoustic profile only;
IP links send whole. `cot` is never sent on acoustic (§6.1).

### 4.3 `Command` (C2 → vehicle)

| Field | Type | Notes |
|---|---|---|
| `command_id` | string | Idempotency key (§3.1) |
| `kind` | enum `CommandKind` | See below |
| `mission_id` | string, optional | Required for mission-scoped kinds; may be `MSN-` or `TAKM-` |
| `params` | oneof per kind | Typed, SI units |
| `payload_format`, `cot_payload` | enum, bytes | **draft.3.** `cot_payload` (CCP-1 command, §6.4) is present when `payload_format = PAYLOAD_COT`. `kind`/`params` stay mandatory, and the vehicle cross-checks them against the CoT (`PAYLOAD_MISMATCH`). |
| `issued_at`, `expires_at` | Timestamp | Absolute expiry replaces relative TTL on the wire (C2 keeps `ttlSeconds` internally) |
| `priority` | enum `ROUTINE, PRIORITY, FLASH, EMERGENCY` | Same scale as `C2Envelope.priority` |
| `origin` | `Origin` | |
| `preempts` | repeated string | Optional. `command_id`s / `mission_id`s this command is meant to override. The operator confirmed the override (§11). |

`CommandKind` v1 (vehicle-neutral names; each vehicle advertises the subset it supports):

| Kind | Params | Lapris today | Notes |
|---|---|---|---|
| `PAUSE`, `HOLD` | — | `Pause` | **draft.5 (Lapris §17 item 10):** two **distinct wire values** that are **semantic aliases** for one vehicle-defined hold (loiter, station-keep, hover, stop). Both must be accepted and advertised; a vehicle may map both to its `Pause` (Lapris does for M1). Both are fast-path-eligible (§10.8). |
| `RESUME` | — | `Resume` | |
| `ABORT_MISSION` | `post_action` (`HOLD, RTB, RALLY, SAFE_STATE`) | `Abort` | |
| `RETURN_TO_BASE` | — | `ReturnToBase` | |
| `START_MISSION` | `mission_id`, `content_sha256` | (library select) | Starts a stored mission |
| `SELECT_MISSION` | `mission_id`, `content_sha256` | ADR-0013 select | |
| `SKIP_TO_ITEM` | `operator_index` | — | Uses the operator index, not the refined index (`MissionPlan::operator_index`) |
| `SET_SPEED` | `speed_mps` | — | |
| `SET_VERTICAL` | `{ref: DEPTH_DOWN\|ALTITUDE_*, value_m}` | — | Replaces `SetDepth`; UUV uses `DEPTH_DOWN` |
| `GOTO_POINT` | `Wgs84 + vertical, speed_mps?` | — | Later |
| `EMERGENCY` | `type` (`SURFACE, STOP, KILL_PROPULSION, DROP_WEIGHT, LAND, …`) | — | Vehicle advertises which types exist |
| `REQUEST_STATUS` | — | — | Forces a `StateReport` + `MissionStatus` |
| `SET_TAK_DIRECT_TASKING` | `{enabled, reason, policy?: TakDirectPolicy}` | — | **draft.3.** The C2 input of the enable switch (§10.5). `policy` (allowlist, P4 approved); delivery mechanism open (Q-D19) |

`Cancel` (C2 → vehicle): `{target_id, target_kind: COMMAND|MISSION_UPLOAD, reason, origin}`. Cancel withdraws
something **not yet executing** (queued on the vehicle, or a pending upload). Stopping something running is
`ABORT_MISSION`. A cancel that arrives too late is answered `REJECTED / ALREADY_EXECUTING`. C2 may cancel a
`tak_direct` tasking that is still `PENDING_APPROVAL` or `ACCEPTED`. Lapris position P2 (approved with the design): the
vehicle honours that cancel; once the tasking is executing, the cancel enters as an **Operator** command (§10.7, §11.1).

### 4.4 `Ack` (vehicle → C2)

| Field | Type | Notes |
|---|---|---|
| `ref_id` | string | `command_id` or `mission_id` (never `message_id`) |
| `ref_kind` | enum `COMMAND, MISSION_UPLOAD, CANCEL` | |
| `stage` | enum below | |
| `reason` | enum `ReasonCode` | Required when stage ∈ {REJECTED, FAILED, CANCELLED} |
| `detail` | string ≤ 256 | Human text; never parsed |
| `vehicle_time` | Timestamp | |
| `veto` | optional `{category, constraint}` | When `lapris-command` vetoed (SYSTEM.md §5.2) |
| `origin` | `Origin` | **New.** Copied from the command/mission it acknowledges; `tak_direct` for Path B taskings |
| `received_via` | enum `C2_REST, C2_SURFACELINK, C2_ACOUSTIC, TAK_DIRECT` | **New.** Link the acknowledged item first arrived on |
| `duplicate` | bool | **New.** True when this ack answers a repeat (same `command_id`, or same `tasking_key`, §10.2). C2 does not count it as a new event. |
| `seen_via` | repeated (same enum) | **New.** Every link the item has arrived on so far |
| `payload_format`, `content_sha256`, `tasking_key`, `cot_uid` | | **draft.3.** What the vehicle accepted or ran (§6.7). `cot_uid` is the lineage, set for TAK and CCP-1 items. |
| `superseded_by` | string, optional | **draft.3.** Set with `CANCELLED(SUPERSEDED)` (§10.4) |

`stage` = `RECEIVED → [PENDING_APPROVAL →] ACCEPTED | REJECTED → EXECUTING → COMPLETED | FAILED | CANCELLED`.
`PENDING_APPROVAL` is only valid for `origin.ingress = TAK_DIRECT` (the vehicle gate is deciding). C2-only states
(never sent by a vehicle): `QUEUED`, `SENT`, `EXPIRED` (as `CommandRoutes.kt` today).

**M1 staged-ack binding (draft.5 r1, Lapris §17 items 1–2).** In M1 the vehicle posts a staged ack on the **legacy** endpoint `POST /api/v1/commands/{id}/ack`. The body is backward compatible: the legacy `{success, detail}` pair plus the staged fields `stage, reason, duplicate, ref_id, ref_kind, payload_format, content_sha256, seen_via` (`success` is derived from `stage`). There is **no `VALIDATED` stage** — a document that validates is `ACCEPTED`, one that fails is `REJECTED` — so any `VALIDATED` field is optional and never sent. **C2's JSON decoder ignores unknown fields** so the vehicle may add fields ahead of C2. The richer `POST /api/v1/vehicles/{id}/acks` endpoint, `GET …/missions/pending` and `POST …/capabilities` are **M2** (§14); M1 uses an in-process `CapabilityReport`.

`ReasonCode` (closed set, extended additively): `UNSUPPORTED_VERSION, UNSUPPORTED_CAPABILITY, INVALID_PARAMS,
VALIDATION_FAILED, DIGEST_MISMATCH, WRONG_VEHICLE, EXPIRED, STATE_CONFLICT, ALREADY_EXECUTING, SAFETY_VETO,
KEEP_OUT_VIOLATION, ENVELOPE_VIOLATION, PREEMPTED, LINK_LOST, AUTH_FAILED, STORAGE_FAILED, INTERNAL`, plus new:
`GATE_REJECTED` (vehicle TAK gate said no), `GATE_TIMEOUT`, `SENDER_NOT_ALLOWED` (TAK sender outside the vehicle
allowlist),
`PREEMPTED_BY_C2`, `PREEMPTED_BY_TAK_DIRECT`. **draft.3** adds:
- `SUPERSEDED`: a newer version in the same lineage replaced it (§10.4).
- `TAK_DIRECT_DISABLED`: the effective switch is off (§10.5).
- `PAYLOAD_INVALID`: CCP-1 profile violation.
- `PAYLOAD_MISMATCH`: typed fields and CoT disagree.
- `UNSUPPORTED_PAYLOAD_FORMAT`.

**draft.4** adds `RATE_LIMITED`: a TAK sender over its abort/hold fast-path rate limit (§10.8).

`DUPLICATE_TASKING` is **withdrawn** and, as of **draft.5 r1 (M1-A item 8)**, is **removed from the closed set** (it is not represented in `lapris-c2-contract`): under key v2, different content means a different key, so it is a supersede.

### 4.5 `MissionStatus` (vehicle → C2; on every state change, plus at a profile-defined rate while executing)

`mission_id` (`MSN-` or `TAKM-`), `content_sha256` (what is actually running), `payload_format`, `origin`, `superseded_pending` (draft.3, §10.4), `state` (reuse
`poseidon.mission.MissionState`: `RECEIVED, VALIDATING, REJECTED, READY, EXECUTING, PAUSED, COMPLETING, COMPLETE,
ABORTED, FAILED`), `state_reason` (`ReasonCode`), `operator_item_index`, `items_total`,
`action {name, status, progress, failure_cause}` (promotes today's REST-only BT action-feedback fields),
`distance_remaining_m`, `eta`.

### 4.6 `StateReport` — SA / telemetry (vehicle → C2)

| Field | Type / unit | Notes |
|---|---|---|
| `vehicle_time` | Timestamp UTC | |
| `position` | `{lat_deg, lon_deg}` WGS84 | |
| `vertical` | `{ref, value_m}` | UUV: `DEPTH_DOWN`. Optional when `vertical_ref = NONE`. |
| `position_sigma_m`, `vertical_sigma_m` | double, optional | **Agreed in principle by Lapris (`position_sigma_m`).** Needed for CoT `ce`/`le`. |
| `fix_source` | enum `GNSS, INS, DVL_DR, USBL, LBL, FUSED, NONE` | **Agreed in principle by Lapris.** Superset of C2 nav modes |
| `course_deg`, `heading_deg` | degrees true, 0–360 | Degrees at the I/O boundary (SYSTEM.md §8) |
| `speed_mps` | m/s | Wire is SI; C2 converts to knots for display |
| `attitude` | `{roll_deg, pitch_deg}` optional | |
| `battery_fraction` | 0–1 | Matches Lapris today (C2 currently stores percent) |
| `ops_state`, `mission_state` | enums | Today `u8`; name them in proto |
| `active_tasking` | `{ref_id, ingress, source, tasking_key?, payload_format}` optional | **New.** What is driving the vehicle right now (§11.2) |
| `health` | repeated `{subsystem, state: OK\|DEGRADED\|LOST, reason}` | Aligns with Lapris ADR-0016 (Proposed) |
| `extensions` | `map<string, double>` | Platform extras without schema churn |

Today's camelCase REST telemetry stays accepted. `StateReport` is its proto-defined successor; C2 maps both.

### 4.7 `Heartbeat` (both directions)

`seq`, `uptime_s`, `link_profile`, `last_seq_received` (lets each side detect gaps and resend), `queue_depth`,
`clock_offset_estimate_ms`. Interval comes from the link profile (IP: 5 s; acoustic: per comms schedule).
**New (vehicle → C2):** `links[]` = `{link: C2_REST|C2_SURFACELINK|C2_ACOUSTIC|TAK_DIRECT, state: UP|DEGRADED|DOWN,
last_rx, last_tx, tak_server_id?}`, `command_authority` = `{holder: NONE|C2|TAK_DIRECT, ref_id?, since}`, and
`pending_tak_direct_reports` (count in the vehicle's report outbox). **draft.3:** `tak_direct_state` =
`{local_enabled, c2_enabled, c2_setting_command_id, effective, changed_at}` (§10.5) and `sa_publisher_active` (§10.6). Sent on every heartbeat and immediately when it
changes (§11.2).

### 4.8 `TakDirectTaskingReport` (vehicle → C2) — new in draft.2

Sent **once** per tasking, when the vehicle first receives a TAK tasking itself (Path B), before or alongside its first
`Ack` (`RECEIVED`). It gives C2 the content C2 never saw. All later progress uses the normal `Ack` / `MissionStatus`
with `ref_id` = the `TAK-` / `TAKM-` id and `origin.ingress = TAK_DIRECT`. Rejections under the enable switch
(`TAK_DIRECT_DISABLED`) are reported as well.

| Field | Type | Notes |
|---|---|---|
| `ref_id` | string | `TAK-<key>` (command) or `TAKM-<key>` (route/mission) |
| `origin` | `Origin` | `ingress = TAK_DIRECT`, `source = TAK_DIRECT`, `tak` fully populated (incl. `tasking_key`, `payload_sha256`, `supersedes`) |
| `tasking` | oneof `Command command` \| `MissionSummary mission` | The tasking as the vehicle translated it into `c2v` terms |
| `MissionSummary` | `{content_sha256, payload_format, wire_profile, item_count, bbox, document?}` | `document` (exact bytes) only on IP links and only if ≤ `max_mission_bytes` |
| `raw_cot` | bytes, optional | Exact CoT bytes, ≤ 64 KiB, IP links only. `origin.tak.raw_sha256` is always present. |
| `received_at` | Timestamp | Vehicle clock |
| `gate_state` | stage enum | Stage at the time of the report (usually `RECEIVED` or `PENDING_APPROVAL`) |

Delivery is **lossless store-and-forward** (ADR-0016 allows queuing for audit/telemetry): the vehicle keeps reports in
its outbox until C2 confirms them (`Heartbeat.last_seq_received` ≥ the report's `seq`, or a 2xx on REST). On
reconnect it sends the backlog in `seq` order. A report that was never delivered is visible to C2 as
`pending_tak_direct_reports > 0`.

## 5. Ack semantics

### 5.1 State machine (one per `command_id` / `mission_id`, regardless of link)

```text
C2 path:   QUEUED ──deliver──▶ SENT ──(vehicle) RECEIVED ──▶ ACCEPTED ──▶ EXECUTING ──▶ COMPLETED
             │                   │                  └──▶ REJECTED(reason)        └──▶ FAILED(reason)
             │                   └── no RECEIVED before expires_at ──▶ EXPIRED (C2-only)
             └── Cancel before delivery ──▶ CANCELLED (C2-only, never sent)

tak_direct: (TakDirectTaskingReport) RECEIVED ──▶ PENDING_APPROVAL ──▶ ACCEPTED ──▶ EXECUTING ──▶ COMPLETED | FAILED
                                                        └──▶ REJECTED(GATE_REJECTED | GATE_TIMEOUT | SENDER_NOT_ALLOWED | …)
            any non-terminal stage ──▶ CANCELLED(PREEMPTED_BY_C2) when a C2 command overrides it
            not executing ──▶ CANCELLED(SUPERSEDED | TAK_DIRECT_DISABLED)          (draft.3, §10.4–10.5)
            EXECUTING ──▶ CANCELLED(SUPERSEDED) only when the approved successor starts
```

- **Instantaneous commands** (PAUSE, RESUME, REQUEST_STATUS) may jump `RECEIVED → COMPLETED` in one ack.
- **Long-running** (START_MISSION, RETURN_TO_BASE, GOTO_POINT) report `EXECUTING`, then their terminal stage.
  Progress goes in `MissionStatus`, not in repeated acks.
- **Mission upload:** `RECEIVED` (bytes in) → `ACCEPTED` (digest ok, validated, stored, ADR-0013) or
  `REJECTED(VALIDATION_FAILED | DIGEST_MISMATCH | KEEP_OUT_VIOLATION …)`. Starting it is a separate `START_MISSION`
  unless `activation = STORE_AND_START`. **draft.5 r1 (M1-A item 8):** in M1 `ACCEPTED` means **stored, not
  started**, and `STORE_AND_START` is **not implemented** — a stored mission starts only on a later `START_MISSION`.
- **Preemption:** a newer command that supersedes a running one (e.g. ABORT during RTB) ends the old one with
  `CANCELLED(PREEMPTED)`. When the newcomer came from the other origin, the old one ends with
  `PREEMPTED_BY_C2` / `PREEMPTED_BY_TAK_DIRECT`.

### 5.2 Timeouts (C2 side, per link profile, stored on the profile)

| Timer | IP (`ip`) default | Acoustic (`submerged_uuv_v1`) |
|---|---|---|
| Delivery → `RECEIVED` | 10 s, then resend same `command_id` (new `message_id`), backoff ×2, until `expires_at` | Next comms window (existing outbox / TTL) |
| `RECEIVED` → `ACCEPTED/REJECTED` | 30 s → show "no decision" warning | Next window |
| `EXECUTING` silence | 3 × status interval → mark "unconfirmed", never auto-fail | Use estimated state (FleetDigest) |
| tak_direct `PENDING_APPROVAL` | No C2 timer (the vehicle gate owns it); show the age | — |

C2 never infers COMPLETED. C2 also never auto-resends after `RECEIVED`.

### 5.3 Idempotency and ordering (vehicle side; Lapris agreed in principle to `command_id` dedupe)

1. Keep **one** bounded dedupe ledger for **all links** (C2 REST, SurfaceLink, acoustic, TAK direct), keyed by
   `command_id` / `mission_id` → `{last Ack, seen_via[], tasking_key?, content digest}`. Retention ≥ max TTL
   (1 h is enough); persist across restart when the onboard library is configured. **draft.5 r1 (M1-A item 8):** the
   M1-A ledger (`lapris-c2-contract`) uses a **bound of 4096 entries** and **3600 s retention**, persisted via an
   atomic rewrite; it **stores** a caller-supplied `tasking_key` as a secondary index but does **not compute** the
   c2v key.
2. Also index the ledger by `tasking_key` and by lineage (`vehicle_id`, CoT `uid`) for supersede (§10.2, §10.4).
3. Duplicate `command_id` from any link: **do not execute again**. Resend the last Ack with `duplicate = true`
   and the updated `seen_via`. This makes the 30 s lease re-claim, network retries, and the dual-path double
   arrival safe.
4. Duplicate `message_id` inside the replay window: drop silently (today's `ReplayGuard`), which is correct only
   because retries now carry a new `message_id`.
5. `expires_at` in the past (allow ±5 s skew; profile-configurable) → `REJECTED(EXPIRED)`.
6. Commands for one vehicle are applied in arrival order per origin. Each link keeps its own `seq`, and a late,
   lower-`seq` mission-control command from the same link is `REJECTED(STATE_CONFLICT)` if a newer one has already
   been applied. Ordering across origins is arbitration, which belongs to Lapris (§11).

### 5.4 Claim rows and legacy rows (draft.5 r1, M1-A items 4, 7)

The claim/lease rows C2 serves on the existing Ktor path gain **additive, camelCase** fields alongside today's typed
row. All are optional so a legacy consumer is unaffected:

| Field | Default when absent | Notes |
|---|---|---|
| `payloadFormat` | `json` | `json` or `cot`. |
| `wireProfile` | `cot`→`c2v_cot_1`; `json` **command**→`c2v_cmd_1`; `json` **mission**→`lapris_json` | Default depends on `payloadFormat` **and** `refKind`. The `json:`/`cot:` prefix form is accepted and normalized. A profile that does not match → `VALIDATION_FAILED` (e.g. a `json` mission with `c2v_cmd_1`). |
| `contentSha256` | (unset) | Hex digest per §6.5. |
| `document` | (unset) | Exact payload bytes as UTF-8 text. |
| `refKind` | `command` | One of `command`, `mission_upload`, `mission`. `cancel` is **not** supported in M1 → `UNSUPPORTED_CAPABILITY`. |
| `taskingKey` | (unset) | Stored by the vehicle ledger, computed by C2 (the vehicle does not derive it, §5.3). |
| `messageId` | (per transmission) | UUIDv7, **new on every (re)claim**; the `command_id`/`mission_id` stay the same (§5.3, §14). |

**Legacy rows (item 7).** A legacy row that carries no `payloadFormat` is treated as `json`. If such a row names a
`type` the vehicle does not recognise, it is **dropped silently** (today's behaviour — never an ack). But a row that
**does** carry `payloadFormat` and names an **unknown command** is answered `UNSUPPORTED_CAPABILITY`, because the
richer row is an explicit c2v claim and the vehicle must account for it.

**Command payload profile (items 5; Lapris @ 1c44689).** JSON operator commands (`{"type":"PAUSE"}`, …) use the distinct profile id **`c2v_cmd_1`** (advertised as `json:c2v_cmd_1`), separate from the mission profile `json:lapris_json`. On a **command** row an absent `wireProfile` defaults to `c2v_cmd_1`; the accepted tokens are `c2v_cmd_1` / `json:c2v_cmd_1`, **plus** `lapris_json` / `json:lapris_json` as a **deprecated transitional alias** for legacy command rows only. **C2 stamps `c2v_cmd_1` on every new command row it authors and never sends the alias; the alias is removed at M2.** A JSON **mission** with `wireProfile = c2v_cmd_1` is `VALIDATION_FAILED`.

**Rejected rows on the poll path (Lapris @ 1c44689).** A row C2 (or the vehicle) rejects is answered `REJECTED` on the legacy `POST /api/v1/commands/{id}/ack` (§4.4), and the **poll itself still succeeds** — one bad row does not fail the claim/lease poll or the sibling rows. C2 accepts a 2xx poll that carries both served rows and separately-acked rejections.

## 6. Payloads: `json` and `cot` (new in draft.3; replaces "Mission document (unchanged in v1)")

### 6.1 `payload_format`

| Field (on `MissionUpload`, `Command`, `Ack`, `TakDirectTaskingReport`) | Values | Notes |
|---|---|---|
| `payload_format` | `PAYLOAD_JSON` \| `PAYLOAD_COT` | prose `json \| cot` |
| `wire_profile` | `lapris_json` (json) \| `c2v_cot_1` (cot, CCP-1) | Versioned profile, one per format today |
| `document` / `cot_payload` | bytes | Exact bytes, hashed as received (bytes-as-contract, ADR-006/007, Lapris ADR-0014) |

- **Capability.** The vehicle advertises `payload_formats` (e.g. `["json:lapris_json", "cot:c2v_cot_1"]`).
  Sending an unadvertised format is refused at C2 (422, `UNSUPPORTED_CAPABILITY`).
- **Format choice.** The per-vehicle default lives in the Vehicle Profile (`wire_profile`, ADR-004; default stays
  `lapris_json` until M1 passes). An operator may override it per deploy.
- **Links.** `cot` is sent only on IP links (REST, SurfaceLink). On acoustic it is refused (422): CoT does not fit
  the ~300-byte budget, and ADR-003 is unchanged.
- **One meaning.** A JSON mission and its CCP-1 twin are **the same mission** for the vehicle: one decoder output
  type and one `prepare_mission` path (ADR-0013). Equality is enforced by §6.9.

### 6.2 JSON (`lapris_json`, unchanged)

The fields Lapris parses today (`id`, `vehicle_id`, `default_speed_kts`, `default_depth_m`,
`track.waypoints[{id, position{latitude_deg, longitude_deg, depth_m?}, speed_kts, radius_m}]`,
`constraints{max/min_depth_m, max_speed_kts, keepout_volumes[]}`, `contingency`), plus what `LaprisMissionJson.kt`
emits (`mission_type`, waypoint `behavior`, `loiter_secs`, constraints, contingency actions). A proto-derived
`MissionDocument` remains a v2 follow-up (ADR-007).

### 6.3 CCP-1 missions (C2-authored CoT route)

The event is a standard ATAK-renderable route. Everything CoT lacks travels in one Poseidon detail extension,
`<__c2v>` (neutral namespace, defined in the shared library, §8), which standard TAK clients ignore. The
extension has one root element per event, `<__c2v v="1.0">`, with exactly one form child: `<mission>` (with its
siblings below) or `<task>` (§6.4). Lapris's draft `__lapris` and C2's draft `__poseidon` are both replaced (§8.4).

```xml
<?xml version="1.0" encoding="UTF-8"?>
<event version="2.0" uid="poseidon.<instance>.plan.<plan_or_mission_id>" type="b-m-r" how="h-g-i-g-o"
       time="…Z" start="…Z" stale="…Z">
  <point lat="<wp0 lat>" lon="<wp0 lon>" hae="9999999.0" ce="9999999.0" le="9999999.0"/>
  <detail>
    <contact callsign="<mission name>"/>
    <link uid="<uid>.wp.0" type="b-m-p-w" point="38.9784560,-76.4848920,9999999.0" callsign="WP-0" relation="c"/>
    <link uid="<uid>.wp.1" type="b-m-p-w" point="38.9811230,-76.4801110,9999999.0" callsign="WP-1" relation="c"/>
    <link_attr method="Watercraft" direction="Infil" routetype="Primary" order="Ascending Check Points"/>
    <__c2v v="1.0" profile="c2v_cot_1">
      <mission mission_id="MSN-…" vehicle_id="lapris-1" mission_type="TRANSIT" vertical_ref="DEPTH_DOWN" units="si"/>
      <defaults speed_mps="1.800" vertical_m="5.00" radius_m="10.00"/>
      <wp i="0" id="WP-0" behavior="WAYPOINT" speed_mps="1.800" vertical_m="5.00" radius_m="10.00" loiter_s="0"/>
      <wp i="1" id="WP-1" behavior="WAYPOINT" speed_mps="1.800" vertical_m="8.00" radius_m="10.00" loiter_s="0"/>
      <constraints max_vertical_m="50.00" min_vertical_m="0.00" max_speed_mps="2.572" max_duration_s="14400"
                   max_comms_blackout_s="1800" min_battery_rtb_pct="30" min_battery_abort_pct="15"/>
      <zone_ref kind="geofence" id="…"/>                                  <!-- 0..n, mirrors geofence_zone_ids -->
      <keepout id="…" kind="obstacle" category="…" lat="…" lon="…" radius_m="…" position_sigma_m="…" version="…"/>
      <contingency on_comms_loss="SURFACE" on_low_battery="RTB" on_geofence_breach="ABORT" on_sensor_fault="RTB"
                   on_nav_degraded="SURFACE" max_comms_blackout_s="1800" rtb_battery_pct="30" abort_battery_pct="15">
        <rally lat="…" lon="…" vertical_m="0.00"/>
        <recovery lat="…" lon="…" vertical_m="0.00"/>
      </contingency>
    </__c2v>
  </detail>
</event>
```

**Required.**
- `event@type = b-m-r` and a stable `uid`. Lineage is the Poseidon plan id when the mission came from a plan
  (ADR-006 `plan_mission_id`), otherwise the `MSN-` id.
- At least one `link` of type `b-m-p-w` or `b-m-p-c`.
- `__c2v@v/profile` and `__c2v/mission@mission_id/vehicle_id/mission_type/vertical_ref/units`.
- Exactly one `<wp>` per route link, `i` contiguous from 0 and matching the link order. `<defaults>` and
  `<constraints>` are always present. `<keepout>`, `<zone_ref>` and `<contingency>` appear when JSON has them.

**Fields CoT lacks, and where they go.**
- Vertical (depth or altitude), speed, acceptance radius, behavior, loiter, mission type, constraints, keep-out,
  contingency, vehicle assignment: all in `__c2v`, **in SI units** (m/s, m, s).
- Link `point` hae is `9999999.0` (unknown) for `DEPTH_DOWN` vehicles. For `ALTITUDE_HAE` vehicles it equals
  `wp@vertical_m` (C2 checks that they match). **`__c2v` is authoritative** for the vertical.
- The vehicle's **envelope is not sent**; the vehicle owns it (ADR-004 / Lapris config). The mission's own limits
  travel in `<constraints>`, as in JSON.
- `time`/`start` = authoring time. `stale` = mission `not_after`, or authoring time + 24 h. `how = h-g-i-g-o`.

**Forbidden in CCP-1 from C2:** `remarks` carrying instructions, `__c2v` children or attributes unknown to the
negotiated profile version (strict schema, §8.4), DTD, processing instructions other than the XML declaration, comments. Comments above are illustrative only.

**Number format:** lat/lon 7 decimal places; `speed_mps` 3; `vertical_m`, `radius_m`, `*_sigma_m` 2; integers for
seconds and percentages. Attributes in the order shown, one space between attributes, LF line endings. C2 produces
**byte-identical output** for the same domain mission (golden vectors), so `content_sha256` is reproducible.

### 6.4 CCP-1 commands (C2-authored CoT tasking)

```xml
<event version="2.0" uid="poseidon.<instance>.cmd.<command_id>" type="t-x-c2v-task" how="h-g-i-g-o" time="…" start="…" stale="<expires_at>">
  <point lat="<vehicle last lat or 0>" lon="…" hae="9999999.0" ce="9999999.0" le="9999999.0"/>
  <detail>
    <__c2v v="1.0" profile="c2v_cot_1">
      <task command="ABORT_MISSION" target="lapris-1" command_id="CMD-…" mission_id="MSN-…" post_action="RTB" priority="FLASH"/>
    </__c2v>
  </detail>
</event>
```

- `__c2v/task@command` uses the `CommandKind` names (§4.3). Kind-specific params are attributes with SI names
  (`speed_mps`, `vertical_ref`, `vertical_m`, `operator_index`, `lat`, `lon`, `emergency_type`, `post_action`).
- **Cross-check.** The `c2v` `Command` still carries the typed `kind`/`params`. The vehicle parses the CoT and must
  derive the same kind and params, otherwise `REJECTED(PAYLOAD_MISMATCH)`. The typed fields are the routing key; the
  CoT is the executed payload.
- `stale` = `expires_at`. The type string `t-x-c2v-task` is a proposal (Q-D16): it must not collide with any
  type the chosen TAK server or clients use.
- The same profile is what an ATAK plugin or data-package template would emit on Path A/B (proposal §8.2), so one
  vocabulary serves C2-authored and TAK-originated commands.

### 6.5 Hash and ID rules for CoT payloads (consistent with §3.2)

| Value | Computed over | Used for |
|---|---|---|
| `content_sha256` | **Exact bytes** of the CCP-1 XML (or the JSON document) | Execution identity. Vehicle verifies, library stores, acks reference it. Never re-serialized (ADR-007). |
| `tasking_key` | `uid` + CTP-1 payload (§3.2.1), which reads only TAK-standard fields plus `__c2v/task`, **not** `__c2v/mission` or its siblings | Cross-path TAK identity, lineage and supersede. The same route geometry and order have the same key whether a TAK user drew it or C2 authored it. |
| `mission_id` / `command_id` | §3.1 | `MSN-`/`CMD-` for C2-native; `TAKM-`/`TAK-` = tasking key for TAK-originated items |

Consequences:
- **Approving a TAK route unchanged.** C2 authors a CCP-1 that adds the `__c2v` mission form (defaults, constraints), keeps the
  TAK `uid` and leaves the CTP-1 fields untouched. Result: same `tasking_key`, same `TAKM-` id, new `content_sha256`.
  On the vehicle, a `c2v` delivery with that id and `approval_id` **is** the approval of the pending direct item:
  the approved bytes replace the pending ones (Lapris plan §2.2). After execution, it is a `duplicate`.
- **C2 changes geometry** (approve-with-modify). CTP-1 changes, so it is a new key under the same uid: a
  **supersede** (§10.4). This replaces draft.2's "CMD- + tasking_key" rule for modified taskings.
- **`content_sha256` JSON binding (draft.5 r1, M1-A item 3).** On the REST/JSON surfaces the digest travels as
  **hex text**: exactly 64 hex characters, an optional `0x` prefix, case-insensitive, equal to the SHA-256 of the
  **unescaped** `document` / `commandJson` string (the exact payload bytes; no XML/JSON unescaping beyond reading the
  string value, and no whitespace normalization). A malformed token or a mismatch → `REJECTED(DIGEST_MISMATCH)`; a
  legacy row that omits the field is not checked.
- **Hidden payload.** The `__c2v` **mission form** is honoured **only** when the payload arrived over `c2v` from C2
  (`ingress = c2`, digest verified). On Path B the vehicle ignores a mission form that a TAK client sent and uses its
  own defaults (Lapris plan §7: fill from vehicle config). The **task form** is the command itself, so it is read on
  both paths and is inside the tasking key; the
  item still needs C2 or vehicle-gate approval. Otherwise a TAK sender could hide depth or keep-out changes outside the
  tasking key. (Q-D17.)

### 6.6 Validation C2 runs before sending a CoT payload

1. **One source.** Encode JSON and CCP-1 from the **same domain object** (`MissionOrder` / `Command`); never translate
   JSON → CoT text.
2. **Existing gates.** `MissionValidator`, envelope application (ADR-004), keep-out deploy gate (64-volume cap,
   clearance), lifecycle `READY` (ADR-006 freeze where used), RBAC/MFA. These are identical for both formats.
3. **CCP-1 schema.**
   - Required elements are present, and `<wp>` count and order match the links.
   - Indices are contiguous.
   - Vertical and hae are consistent for `ALTITUDE_HAE`.
   - No unknown `__c2v` attributes.
   - Total size ≤ `limits.max_mission_bytes` and ≤ 64 KiB.
   - Well-formed UTF-8 XML 1.0 with no DTD or comments.
4. **Parity round-trip.** Decode the CCP-1 bytes with the C2 decoder into a domain object, and require it to equal the
   source within §6.8 tolerances. Encode it as `lapris_json` and require byte equality with the direct JSON encoding.
   Any failure → 422, not sent.
5. **Capability and link.** The vehicle advertises `cot:c2v_cot_1`, and the delivery link is IP.
6. **Identity.** Compute `content_sha256` and `tasking_key`. Store the exact bytes (`order_bytes`, `payload_format`)
   on the mission/command row. Bytes are never regenerated later; a redeploy sends the stored bytes.

### 6.7 How acks and status reference a CoT payload

`Ack` and `MissionStatus` gain `payload_format`, `content_sha256` (what the vehicle accepted or is running) and
`cot_uid` (lineage; empty for JSON). `ref_id` stays the `command_id` / `mission_id`. On a `content_sha256` mismatch
the vehicle sends `REJECTED(DIGEST_MISMATCH)`. A CCP-1 that decodes but violates the profile gets
`REJECTED(PAYLOAD_INVALID)` with `detail` naming the element. A typed/CoT disagreement gets
`REJECTED(PAYLOAD_MISMATCH)`.

### 6.8 JSON ↔ CCP-1 mapping (C2 encoder `C2vCotMission`, §6.10)

| `lapris_json` | CCP-1 | Fidelity |
|---|---|---|
| `id` | `__c2v/mission@mission_id` | Lossless |
| (lineage) | `event@uid` | Not in JSON (JSON has no lineage) |
| `vehicle_id` | `__c2v/mission@vehicle_id` | Lossless |
| `mission_type` | `__c2v/mission@mission_type` | Lossless (same enum names) |
| `default_speed_kts` | `defaults@speed_mps` | Unit conversion, 3 dp m/s. Round-trip tolerance 0.002 kt |
| `default_depth_m` | `defaults@vertical_m` + `vertical_ref=DEPTH_DOWN` | 2 dp. JSON has no vertical ref: other refs are **CoT-only** until JSON v2 |
| `waypoints[i].position.latitude/longitude_deg` | `link[i]@point` lat,lon | **Lossy below 7 dp** (≈1.1 cm). JSON keeps full double |
| `waypoints[i].position.depth_m` (absent = default) | `wp[i]@vertical_m` (absent = default) | Lossless incl. absence |
| `waypoints[i].id` | `link[i]@callsign` + `wp[i]@id` | Lossless (`wp@id` authoritative; callsign may be display-trimmed) |
| `behavior`, `speed_kts`, `radius_m`, `loiter_secs` | `wp[i]@behavior/speed_mps/radius_m/loiter_s` | Lossless except the speed conversion |
| `track.total_distance_m`, `estimated_duration_secs` | — | **Not carried** (derived; the vehicle and C2 recompute) |
| `constraints.max/min_depth_m`, `max_speed_kts` | `constraints@max/min_vertical_m`, `max_speed_mps` | Conversion for speed |
| `constraints.min_battery_rtb/abort_pct`, `max_duration_secs`, `max_comms_blackout_secs` | `constraints@…` | Lossless |
| `constraints.geofence` (null today), `geofence_zone_ids`, `exclusion_zones` | `<zone_ref kind=geofence\|exclusion id>` | **Ids only** in v1: zone geometry is not carried in either format today |
| `constraints.keepout_volumes[]` | `<keepout …/>` | Lossless (same fields, same sort by id) |
| `contingency.*` | `<contingency …>` + `<rally>`/`<recovery>` | Lossless |
| — | `contact@callsign`, `link_attr`, `how`, `time/start/stale` | **CoT-only display or meta.** Dropped going to JSON. `link_attr@method/direction` are in CTP-1 but do not execute. |
| (future `mission_params` survey/area) | — | Not in either format yet; adding it means a `c2v_cot` minor bump and a JSON change in step |

What a **standard TAK client** sees of a CCP-1 mission: the route geometry and names only. ATAK ignores `__c2v`.
A route **edited in ATAK** and sent back loses `__c2v`, so it re-enters as a Path A/B TAK tasking that needs
review. It is never treated as the original approved mission.

### 6.9 Parity vectors (shared library, §8.6)

`c2v/vectors/payload-parity/v1/<case>/{mission.json, mission.cot.xml, expected.json}`:
- C2 encoders must reproduce both files **byte-for-byte**.
- The Lapris JSON decoder and CoT decoder must produce the same `MissionPlan` (waypoints, speeds, radii, vertical,
  keep-out, constraints, contingency points), compared with the tolerances above.
- **Cases:** minimal transit; per-waypoint depth incl. 0.0 surface and absent; keep-out volumes; contingency points;
  checkpoints; 1 and max-waypoint routes; non-ASCII mission name; boundary coordinates (±180 lon, ±90 lat
  rejected/accepted); speed conversion edge values.
- **Command vectors** go under `c2v/vectors/payload-parity/v1/commands/`.
- A change to either encoder that alters bytes is a profile version bump, never a silent change.

### 6.10 New components (where the code lives)

Codec, mapping and profile validation live in the **shared library** (§8). Poseidon C2 keeps a thin adapter. The full
split is in §8.5.

| Component | Where | Role |
|---|---|---|
| `c2v-cot` mission + task codecs (`C2vCotMission`, `C2vCotCommand`) | library: Kotlin `commonMain` artifact + Rust crate | CCP-1 encode/decode, byte-stable output |
| `c2v-cot` CTP-1 + tasking key | library | §3.2, same code for C2, the vehicle and other robots |
| Mapping + parity checker (`lapris_json` ↔ CCP-1) | library, profile module `c2v-profile-lapris-json` | §6.8 table as code, §6.6 step 4 |
| Profile/schema validator | library | §6.6 step 3 (structure, size, no DTD) |
| `CotPayloadValidator` | C2 server, `io.poseidon.server.tak` | Orchestrates §6.6: C2 gates (MissionValidator, envelope, keep-out, RBAC) + library checks |
| `MissionWireEncoder` (exists, `server/.../sitl/`) | C2, extend | Select the encoder by `payload_format`; export `.cot.xml` for SITL |
| Mission/command authoring UI + `order_bytes` storage | C2 | Domain object → library encoders; stores exact bytes |

## 7. Transport bindings (grounded in what exists)

| Binding | Use | Change vs today |
|---|---|---|
| **REST/HTTPS (proto3-JSON)** | SITL now; any IP vehicle. `cot` payloads allowed (bytes field) | Keep `claim`/lease polling. Add `POST /api/v1/vehicles/{id}/acks` (staged `Ack`), `…/mission-status`, `…/capabilities`, **`…/tak-direct-reports`**, `GET …/missions/pending` (uploads). Keep `/commands/{id}/ack {success,detail}` as legacy (`success` → `COMPLETED`, else `FAILED/INTERNAL`). |
| **gRPC `SurfaceLink`** | Real vehicle on WiFi/RF (SYSTEM.md §12 preferred link) | Put `c2v.v1.Envelope` in `AuthEnvelope.payload`; add `rpc Session(stream AuthEnvelope) returns (stream AuthEnvelope)` for push both ways. HMAC + replay as today; add mTLS on the channel. |
| **MQTT acoustic (ADR-003)** | Submerged UUV | No byte change in v1. Mapping table: `Command` kinds ↔ acoustic `CMD_*`; `Ack 0x11` ↔ `Ack{stage}` (needs a stage byte in a new frame type later, not an in-place edit of 0x11). `TakDirectTaskingReport` is not sent acoustically in v1. It waits for an IP link; only the count in a compact heartbeat is a later option. |
| **TAK direct (vehicle ↔ TAK server)** | Path B and vehicle SA (`sa_publisher = vehicle`), vehicle-owned | Not a `c2v` binding. Rust transport is the **`bitcloud-labs/RusTAK` fork** (§7.1): TLS 8089 with mTLS, dev 8087, optional multicast 239.2.3.1:6969. rustak hands **raw bytes** to `c2v`; rustak's `xmltree` builders are not used for tasking. C2-authored CoT always travels **inside `c2v`**, never via the TAK server to the vehicle. C2 (Kotlin) does not use rustak. Effects on `c2v`: §4.8, §10, §11. |
| **SITL file export (today)** | M1 | `MissionWireEncoder` also writes `<id>.cot.xml` next to the JSON for the lapris-sim CoT decoder (proposal M1) |

Recommendation: **REST first** (it is the only path that runs end to end today), gRPC second, acoustic mapping
documented but unchanged.

### 7.1 Rust TAK transport: `bitcloud-labs/RusTAK` (draft.5 r2; bit cloud, t16u)

**Approved (bit cloud, t16u, 2026-11-29):** adopt [`rustak`](https://crates.io/crates/rustak) (MIT, v0.1.1,
[~1.5k lines](https://github.com/tesorrells/RusTAK)) and **fork it** under `bitcloud-labs` so Bit Cloud Labs
maintains its own version. Do not change upstream code at fork time; keep the MIT `LICENSE.md` and the
upstream attribution (Trevor Sorrells / tesorrells). No PRs to upstream or to the fork as part of creating it.

- **Intended repo:** `https://github.com/bitcloud-labs/RusTAK`, forked from `https://github.com/tesorrells/RusTAK`
  (crate name `rustak`; keep the upstream repository name `RusTAK`). As of this revision the fork is **approved
  but not yet created**.
- **Pin in Cargo by git revision or tag on that fork, never by crates.io `rustak`.** A typical pin once the
  fork exists:

  ```toml
  rustak = { git = "https://github.com/bitcloud-labs/RusTAK", rev = "<fork main SHA>" }
  ```

- **Upstream snapshot to fork from.** Default branch `main` @
  `c2664f35bab8c7761a889efb7a47ea93cc8a7134` (commit message `version`, 2025-05-20). There are **no git tags and
  no GitHub releases**. crates.io `rustak` 0.1.1 (published 2025-05-20 16:34 EST) records git SHA
  `c7107812800a41c1c95ac82181f03df9004e7742` in `.cargo_vcs_info.json`. That commit is **not on `main`**, but it
  has the **same tree** as `main` HEAD (`0809f4f721763dd3272442a174b3dbfb412a1dd4`). Every packaged source file
  is byte-identical to `main` HEAD (`Cargo.toml` on crates.io is the usual publish rewrite; `Cargo.toml.orig`
  matches HEAD). Pin the fork at `c2664f35…` (or a later fork tag), and treat `c7107812…` as the crates.io
  provenance SHA for 0.1.1.
- **Role.** This fork is the **Rust-side TAK transport** (UDP / TCP / TLS with mTLS) for **M2** and especially
  **Path B**, where the vehicle is a direct TAK client. Endpoints: production streaming TLS **8089**, dev TCP
  **8087**, optional lab multicast UDP **239.2.3.1:6969**. The crate is **vehicle-agnostic** — a shared Bit Cloud
  Labs component, not a Lapris- or UUV-only adapter. Vehicle-specific intake (`lapris-c2-tak`, ledgers, gates)
  sits above it.
- **`c2v` is the only CoT / CCP-1 encoder and decoder.** rustak's `xmltree` helpers (atom / polygon builders,
  `create_cot_*`) are **not byte-exact**, so they must not be used for tasking, CTP-1 keys, or golden vectors.
  rustak hands **raw bytes** to `c2v`. Today's upstream receivers parse newline-delimited XML into
  `xmltree::Element` themselves; the fork needs a raw-bytes path so `c2v` does the decode.
- **C2 (Kotlin) does not use rustak.** Path A TAK connectivity stays in Ktor (`io.poseidon.server.tak`), with
  PKCS12 loading like `TransportTls` / `mqttSocketFactory()`.

**Known gaps we will likely add in our fork** (keep the MIT license and attribution; land these in the fork,
not in `c2v`):

1. **A server-side listener.** Upstream `tcp_receiver` / `tls_receiver` only connect out. `TcpListener` appears
   in tests, not as a public API. Upstream's own roadmap already lists this.
2. **TAK protocol v1 protobuf.** Upstream is CoT XML (protocol v0) only; the README flags protobuf as planned.
   Frame as `0xBF <varint length> TakMessage` (mesh: `0xBF 0x01 0xBF` + `TakMessage`). rustak frames; `c2v`
   still decodes the event.
3. **Reconnect and exponential backoff.** The workers return on disconnect or I/O error and do not retry
   (proposal §4's 1 s → 60 s jittered backoff is C2-side today).
4. **PKCS12 cert loading** so vehicle certs can match C2's MQTT / TAK stores. Upstream mTLS takes a PEM cert
   chain plus a PEM key (`client_cert_chain_pem`, `client_key_pem`, optional `cafile`) only.
5. **Streaming framing for multiple events per TCP read.** Upstream reads one newline-terminated XML line and
   parses it with `xmltree`. A TAK stream can deliver more than one event per read, and protobuf uses
   length-prefix frames, not newlines. Add a framing / raw-bytes path that does not go through `xmltree`.

## 8. Shared library: standalone, robot-agnostic (replaces "shared schema submodule")

**Direction (bit cloud; first relayed by Lapris, confirmed by bit cloud's design approval on 2026-11-28):** the shared schema is a **standalone,
robot-agnostic shared library repo** that other Bit Cloud robots can use, **not** a Lapris/Poseidon submodule. It
holds the `c2v` protos, CoT encode/decode including the custom detail extension, and the golden vectors. Lapris
(Rust), Poseidon C2 (Kotlin) and other robots consume it.

**Approved** as part of the design (bit cloud, 2026-11-28). The repo is **`bitcloud-labs/c2v`** and the extension is
**`__c2v`**.

**In-house and private.** bit cloud: "The shared library is in house so I will decide on license later."
- The repo is private to bitcloud-labs.
- `LICENSE` holds a placeholder ("Proprietary, Bit Cloud Labs; all rights reserved; license to be decided") until
  bit cloud decides.
- Packages publish only to private registries (GitHub Packages / a private cargo registry / SwiftPM over the private
  git), never to public crates.io, Maven Central or npm.
- No third-party code is vendored into it without a license check.

### 8.1 Repo name and layout (name approved; layout as designed)

**Name: `bitcloud-labs/c2v`** (approved). It is named for the contract, not for either consumer.
- Package names: Rust `c2v-*`, Kotlin `io.bitcloud.c2v`, Swift `C2V`.

```text
c2v/
  README.md, CHANGELOG.md, COMPATIBILITY.md, CODEOWNERS, LICENSE (proprietary placeholder; license deferred)
  spec/                       # normative prose: envelope/ack semantics (§4–5), tasking key + CTP-1 (§3.2),
                              #   CoT profile CCP-1 (§6.3–6.5), __c2v extension, mapping tables (§6.8)
  proto/c2v/v1/*.proto        # envelope, capability, mission_upload, command, ack, status, state, heartbeat,
                              #   tak_direct_report, origin   (package c2v.v1; buf.yaml, buf.gen.yaml)
  schema/cot/c2v-ext-1.xsd    # __c2v extension schema, one file per major
  vectors/
    envelope/ ack/            # proto3-JSON + binary, incl. unknown-field variants
    tak-tasking-key/v2/       # §3.2.2 (real ATAK/WinTAK captures required)
    cot-ccp1/                 # CCP-1 mission/task golden XML: byte-exact encode + decode cases + reject cases
    payload-parity/v1/        # §6.9: mission.json ↔ mission.cot.xml ↔ expected plan
    MANIFEST.json             # case list, schema version, sha256 per file
  rust/
    c2v-proto/                # prost (+ optional tonic feature) generated types
    c2v-cot/                  # CCP-1 + CTP-1 + tasking key; hardened XML (quick-xml, no DTD, size caps); no TLS
    c2v-profile-lapris-json/  # lapris_json ↔ domain mapping + parity checker (feature-gated)
    c2v-vectors/              # vector runner as a test helper (+ `c2v-vectors` CLI)
  kotlin/                     # Gradle multi-module, Kotlin Multiplatform
    c2v-proto/                # pbandk generated (ADR-007's Kotlin codegen choice), commonMain
    c2v-cot/                  # commonMain, no JVM-only XML deps (small own reader/writer)
    c2v-profile-lapris-json/
    c2v-vectors-testkit/      # JUnit/kotlin.test helper that loads vectors from the artifact resources
  swift/                      # later (SwiftPM): C2V proto (swift-protobuf) + C2VCot, for the iOS client
  tools/                      # vector generator, CoT capture sanitizer, buf/xsd/lint scripts
```

**What is deliberately not in the library:** TAK server connections, TLS and cert handling, approval gates, audit,
storage, UI, and any robot's planner or actuator code.

### 8.2 Language bindings and codegen

| Binding | Artifact | Codegen | Distribution (private only; channel Q-D25) |
|---|---|---|---|
| Rust (Lapris, other Rust robots) | crates `c2v-proto`, `c2v-cot`, `c2v-profile-lapris-json`, `c2v-vectors` | `prost-build` driven by `buf generate`. Generated code is **checked in** under `rust/c2v-proto/src/gen/`, so consumers need no `protoc`; CI fails if regeneration changes anything | Git tag dependency first (`c2v = { git, tag = "v1.2.0" }`), private registry later |
| Kotlin/JVM + KMP (Poseidon C2 server, Android/Compose, web via Kotlin/JS if used) | Maven `io.bitcloud.c2v:c2v-proto`, `:c2v-cot`, `:c2v-profile-lapris-json`, `:c2v-vectors-testkit` | `pbandk` (ADR-007) via the buf plugin, checked in under `kotlin/c2v-proto/src/commonMain/gen/` | GitHub Packages Maven |
| Swift (iOS client, later) | SwiftPM `C2V`, `C2VCot` | `swift-protobuf` via buf | SwiftPM git tag |
| TypeScript (web, optional) | npm `@bitcloud/c2v` | `buf` + `ts-proto` or `protobuf-es` | Only if the React UI needs typed c2v; today the server mediates |

Rules:
- Generated code is never edited (ADR-007 rule 5). Helpers go in separate files.
- Proto3-JSON is the REST binding. Each binding's JSON output is checked against `vectors/envelope`.
- The CoT codec is **hand-written once per language** against `spec/` and `schema/`. The vectors make the
  implementations agree byte-for-byte.

### 8.3 Versioning and compatibility (tied to `c2v` versions)

- **Library version** is SemVer `MAJOR.MINOR.PATCH`, where **MAJOR = `c2v` contract major** (library 1.x speaks
  `c2v` 1.x).
- **Contract version** (`Envelope.contract_version`, `CapabilityReport.contract_versions`) is `MAJOR.MINOR`:
  - **MINOR** = additive proto fields, new enum values, new optional `__c2v` attributes or elements, new vectors.
  - **MAJOR** = anything breaking (`buf breaking` fails; a field changes meaning; an encoder's bytes change for an
    existing input; the tasking-key algorithm changes).
- **Library PATCH** = fixes that change **no** encoder bytes and no accepted or rejected decision on any vector.
- **Profiles are versioned separately and advertised:**
  - CoT profile `c2v_cot_<major>.<minor>` (CCP-1 = `c2v_cot_1.x`).
  - Tasking key `c2v-tak-key-v2` (the version string is inside the hash).
  - `lapris_json` is versioned by Lapris.
  - A vehicle advertises exact profile versions in `CapabilityReport.payload_formats`. C2 never sends a profile
    minor above what the vehicle advertised.
- **Unknown data:**
  - Protos: unknown fields are preserved and ignored (proto3).
  - `__c2v`: decoders **reject** unknown elements or attributes **within their own minor**. An item that declares a
    higher minor than the decoder knows is rejected with `UNSUPPORTED_VERSION`. A C2-authored mission must never be
    partly understood (fail closed, matching Lapris plan §7).
- **Skew policy:** C2 supports the current and previous contract minor for vehicles in the field. Retiring a minor
  is a CHANGELOG entry plus a C2 release note.
- `COMPATIBILITY.md` lists, per library release: contract versions, profile versions, key version, and the minimum
  Lapris and Poseidon versions known to pass the vectors.

### 8.4 The `__c2v` CoT extension namespace (approved; replaces `__poseidon` and `__lapris`)

- **Name: `__c2v`.**
  - It is neutral: neither C2- nor robot-branded, and it matches the contract and library names.
  - The `__` prefix follows TAK convention for non-standard detail elements, which clients ignore.
- **Shape:**
  - One root element per event, `<__c2v v="MAJOR.MINOR" profile="c2v_cot_1">`, with one form child: `<mission>`
    plus its siblings `<defaults>`, `<wp>`, `<constraints>`, `<zone_ref>`, `<keepout>` and `<contingency>`
    (§6.3), or `<task>` (§6.4).
  - This matches Lapris's single-root-plus-children sketch, so there is one parser and one schema.
- **Schema:**
  - `schema/cot/c2v-ext-1.xsd` is normative for structure; `spec/` is normative for semantics and number formats.
  - No XML namespaces (TAK clients and many CoT parsers handle `xmlns` poorly). The version lives in the `v`
    attribute.
- **Migration:**
  - Library decoders may accept `__lapris version="1"` (Lapris plan §7) and `__poseidon` as **aliases** during
    prototyping only, behind a feature flag that is **off in 1.0**.
  - Encoders only ever emit `__c2v`.
  - Aliases are removed at library 1.0 (Q-D22).
- **OPSEC:** when C2 republishes a route to a TAK server, it strips `__c2v` (§10.6). The extension is meant for the
  vehicle over `c2v`.

### 8.5 C2-side plan: what moves into the library and what stays in Poseidon C2

| Concern | Today in C2 | Destination |
|---|---|---|
| `c2v` protos + codegen | (not yet; `proto/c2.proto`, `mission.proto` are Poseidon-internal) | **Library** (`proto/c2v/v1`). Poseidon's internal protos stay in `poseidon-c2/proto` |
| CCP-1 mission/task authoring and parsing | (new, §6) | **Library** `c2v-cot`. C2 calls `encode(domain)` / `decode(bytes)` |
| CTP-1 canonicalization + tasking key | (new, §3.2) | **Library** (same code computes TAK ids in C2 and on vehicles) |
| Hardened CoT XML reader/writer (proposal §5.1 `CotCodec`) | (new) | **Library** for c2v profiles. The C2 TAK ingest reuses the same reader for general CoT (SA, chat, alerts), but the general-CoT-to-map logic stays in C2 |
| `LaprisMissionJson.kt` (lapris_json encoder) | `shared/commonMain` | **Library** module `c2v-profile-lapris-json`, so parity runs in one place. C2 keeps a typealias/shim for one release. The Lapris owner co-owns this module |
| JSON ↔ CoT mapping table + parity checker | (new, §6.8) | **Library** |
| Profile/structure validation (CCP-1 schema, sizes, no DTD) | (new) | **Library** |
| Mission business validation (`MissionValidator`, envelope application ADR-004, keep-out deploy gate, lifecycle) | server | **Stays in C2** (policy, not wire format) |
| TAK server connection (TLS 8089, enrollment, reconnect, filters), SA/route/chat display, route publish (with `__c2v` stripped) | (new, proposal §3–5) | **Stays in C2** (Kotlin/Ktor, Path A). C2 does **not** use rustak. The Rust Path B connection uses the `bitcloud-labs/RusTAK` fork (§7.1), which is also not part of `c2v` |
| Approval gate / review inbox, supersede UI, enable-switch UI, RBAC/MFA | server + web | **Stays in C2** |
| `tak_audit`, `order_bytes` storage, command queue/leases, transports (REST, gRPC, MQTT) | server | **Stays in C2** |
| MIL-2525/SIDC (`rust-core/sidc.rs`) | rust-core | **Stays in C2** (display). CoT type ↔ SIDC helpers may move later if robots need them |

Dependency direction: Poseidon C2 → `c2v` library ← Lapris (and other robots). The library depends on neither.

### 8.6 Golden vectors in each consumer's CI

- **Library CI (gate for every PR):**
  - `buf lint` + `buf breaking` against the last release tag.
  - XSD validation of every `cot-ccp1` vector.
  - Every binding (Rust, Kotlin JVM + one native/JS target, Swift when present) runs **all** vectors: byte-exact
    encode, decode equality, reject cases, tasking keys, parity.
  - A cross-binding job: Kotlin encodes → Rust decodes, and back.
- **Consumer CI (Lapris, Poseidon C2, other robots):**
  - Pin an **exact** library version.
  - Run the vectors **through the consumer's integration**, not only the library's unit tests, using the testkit
    shipped with each binding (`c2v-vectors` crate / `c2v-vectors-testkit` artifact, vectors bundled as package
    resources with `MANIFEST.json` hashes):
    - Lapris: decode each parity vector into `MissionPlan` / `OperatorCommandEnvelope` through its real decode +
      `prepare_mission` path; assert equal plans for the JSON and CoT twins.
    - Poseidon C2: author from domain fixtures through the real `MissionWireEncoder`; assert byte equality with
      the vectors; run the §6.6 pre-send gate on them.
  - **Blocking:** pinned-version vector tests.
  - **Non-blocking nightly:** the same tests against the library's `main`, to catch drift early.
- **Releases:** a library release is cut only when both first-party consumers' nightly jobs pass against the
  candidate (recorded in `COMPATIBILITY.md`).

#### 8.6.1 Kotlin paths must pass the golden vectors bit-identically (Lapris requirement)

**Requirement (Lapris, adopted):** every Kotlin path must pass the shared golden vectors **bit-identically**, so that
tasking keys match.

**What must match, byte for byte with the vectors:**
- CCP-1 encoder output;
- CTP-1 canonical text;
- `payload_sha256`;
- `tasking_key` hex;
- proto3-JSON envelopes.

**Kotlin paths in scope.** Each one must call the library artifact (`io.bitcloud.c2v:c2v-cot`), never a copy or a
re-implementation, and each runs the vectors in CI:
1. **Ktor `TakTranslator` / ingest (Path A):** computes `tasking_key` for every TAK tasking. This is the path that
   must agree with the vehicle.
2. **Ktor `CotAuthoring` / `MissionWireEncoder`:** CCP-1 bytes and `content_sha256`.
3. **Ktor review inbox:** merging vehicle-reported items with `TakRequest`s, supersede lineage, and dedupe by key.
4. **Ktor `CotPayloadValidator` round-trip** (§6.6).
5. **KMP `shared` targets that author or show missions:** Android, Compose Desktop, the iOS framework if the iOS app
   uses KMP for this, and Kotlin/JS if the web ever computes keys. Each compiled target runs the vectors, not just the
   JVM.

**Known traps the library must handle itself (no platform defaults):**
- **Decimal formatting.** `Double.toString` differs between JVM, JS and Native. The library uses its own
  round-half-even fixed-point formatter.
- **Unicode NFC.** `java.text.Normalizer` is not in `commonMain`. The library ships pinned NFC tables and exposes the
  Unicode version in `COMPATIBILITY.md`.
- **String sorting.** Sort by raw UTF-8 bytes, not by locale collation.
- **Line endings and BOM.** LF only, no BOM.
- **XML attribute order.** Fixed order, never map iteration order.

**Gate:**
- A vector mismatch on any Kotlin target **blocks merge**, in the library and in Poseidon C2.
- The cross-binding job (Kotlin ↔ Rust) runs on every library PR.
- Poseidon C2 CI also runs the vectors through paths 1–4 above, end to end.

### 8.7 Ownership and review (approved with the design; release logistics open)

- **Code review rule** (applies to library code changes only; it has nothing to do with tasking approval): a CODEOWNERS file with a C2 owner and a vehicle owner. Changes to `proto/`, `spec/`, `schema/` or
  `vectors/` need **one approval from each side**. bit cloud is the tie-break and approves MAJOR bumps.
- Bindings may be reviewed by the language owner alone, as long as vectors are unchanged.
- Other robots join CODEOWNERS for profile modules they own.
- Still open: who cuts releases, and which CI hosts publishing (Q-D25).

## 9. Asks of Lapris (status)

| # | Ask | Status |
|---|---|---|
| 1 | Staged `Ack` + `ReasonCode` | Agreed in principle |
| 2 | Dedupe on `command_id` | Agreed in principle; Lapris plan: one ledger across all ingress. **draft.3:** + lineage index and supersede (§10.4) |
| 3 | Static `CapabilityReport` from `vehicles/*.toml` | Agreed in principle. **draft.3:** `payload_formats`, enable inputs, `sa_publisher` (§4.1) |
| 4 | `position_sigma_m` + `fix_source` in telemetry | Agreed in principle |
| 5 | Shared schema ~~submodule~~ → **standalone robot-agnostic library `c2v`** (§8) | Submodule agreed in principle in draft.2; **replaced** by the library `bitcloud-labs/c2v` (confirmed by bit cloud, 2026-11-28). In-house/private; license deferred |
| 6 | `MissionUpload` into the ADR-0013 library over REST with a digest check | Open |
| 7 | **New:** `origin` on acks/status; `TakDirectTaskingReport` with lossless outbox | Open |
| 8 | §3.2 tasking key **v2** (uid + CTP-1 hash), computed identically to C2 | Lapris requested the change; vectors pending real captures |
| 9 | **New:** `Heartbeat.links[]` + `command_authority`; `StateReport.active_tasking` | Open |
| 10 | Precedence | **Aligned to Lapris's model** (newest Operator command; no ingress priority at the actuator) (§11.1) |
| 11 | Later: `c2v.v1.Envelope` inside `SurfaceLink`; `MissionStatus` from BT action feedback | Open |
| 12 | **draft.3:** CCP-1 decoders (mission + command, from the `c2v` library's `c2v-cot` crate) producing the same `MissionPlan`/`OperatorCommand` as JSON; parity vectors in CI (§6) | Open (direction confirmed by bit cloud) |
| 13 | **draft.3:** `[c2.tak] direct_tasking` local input (default off) + persisted C2 input + report both (§10.5) | Requested by Lapris; field names Lapris's |
| 14 | **draft.3:** vehicle publishes its own SA (`sa_publisher = vehicle`) with uid/callsign/type from the shared vehicle config (§10.6) | Matches Lapris plan §3.3 |
| 15 | **draft.5 r2:** Path B / vehicle SA TAK transport uses the `bitcloud-labs/RusTAK` fork, pinned by git rev or tag, never crates.io; raw bytes to `c2v`; no rustak `xmltree` builders for tasking (§7.1) | Approved by bit cloud (t16u). Fork not yet created as of this revision |

## 10. Dual-path TAK (C2-terminated + vehicle-direct)

### 10.1 Flows

```text
              ┌──────────────────── Path A ────────────────────┐
 ATAK/WinTAK ─▶ TAK server ─▶ Poseidon C2 ─(C2 review)─▶ C2 authors json | CCP-1 ─▶ c2v ─┐
                    │                                                                     ├─▶ vehicle ledger ─▶ prepare_mission / lapris-command
                    └── Path B ─▶ rustak fork (transport) ─▶ c2v (decode) ─▶ lapris-c2-tak ─▶ pending inbox ─(C2 review if linked ┐  │
                                                   │            | STORE ONLY if not)  └──┘ (approval returns over c2v, same ids)
 abort / hold from an allowlisted TAK sender: SAFETY FAST PATH on either path, no approval, fully audited (§10.8)
 vehicle ──TakDirectTaskingReport / Ack / MissionStatus (origin.source = TAK_DIRECT)──▶ C2 audit + review inbox + UI
 vehicle ──SA (a-f-*), sa_publisher = vehicle ──▶ TAK server                       (C2 publishes no vehicle SA)
```

### 10.2 Same TAK tasking on both paths: dedupe once, ack once, report once

1. **Same key.** Both receivers compute the same `tasking_key` (§3.2), so the TAK-originated ids are the same:
   `TAK-<key>` / `TAKM-<key>`. When C2 approves a vehicle-heard item it **reuses** the ids the vehicle reported. An
   approved item that C2 completed with `__c2v` keeps the id and gets a new `content_sha256` (§6.5).
2. **Vehicle executes once.** The first *approved* arrival on any link executes. Abort and hold on the safety fast
   path count as approved (§10.8). Every later arrival with the same id
   gets the existing Ack, `duplicate = true` and an updated `seen_via`. A pending (unapproved) direct item is
   **completed** by a `c2v` delivery with the same id and an `approval_id`; that is not a duplicate.
3. **C2 geometry changes** are a supersede in the same lineage (§10.4), no longer a `CMD-` side id.
4. **C2 reports once.** One audit record per `tasking_key` (`paths_seen = {c2, tak_direct}`), merging the C2
   `TakRequest` (Path A) and the vehicle's report (Path B) into one review item when both exist (§10.3).
5. **One reply to TAK.** Lapris position P1, approved with the design (§10.7): the **vehicle alone** sends the TAK
   accept/decline for direct taskings, and **C2 alone** for C2-terminated ones. For an item seen on both paths, the
   ingress of the *first* arrival decides. If the vehicle reported it first, it is a direct tasking, so the vehicle
   replies and C2 suppresses its own reply.

### 10.3 What C2 does with vehicle-direct tasking (visibility and review)

- **Review inbox ("vehicle-heard" items).** When the C2 link is up, a `TakDirectTaskingReport` in
  `PENDING_APPROVAL` creates or merges a C2 review item, labeled "heard by <vehicle> directly". The same
  approve/modify/reject flow as Path A applies. Approve returns a `c2v` `MissionUpload`/`Command` with the vehicle's
  ids, `approval_id`, and (for C2-authored completion) a CCP-1 or JSON payload. Reject sends `Cancel`.
- **C2 unreachable: store only (bit cloud, 2026-11-28).** When the vehicle cannot reach C2, or has never reached
  it, a direct tasking is **stored** in the pending inbox (`approval.kind = VEHICLE_STORE_ONLY`). It is **never
  selected or executed** without C2 approval.
  - There is no two-person or two-identity alternative.
  - The vehicle replies "received, stored, awaiting C2 approval" to TAK (P1).
  - When a C2 link returns, stored items are forwarded in order, as reports in `PENDING_APPROVAL`. Items whose CoT
    `stale` has passed are forwarded as `REJECTED(EXPIRED)` for the record and are not offered for approval.
  - Superseded stored items close as `SUPERSEDED` (§10.4).
  - The **only** exception is abort and hold (§10.8).
- **Audit:** every report, decision and subsequent `Ack`/`MissionStatus` is appended to `tak_audit`
  (`path = tak_direct`): raw CoT bytes or hash, `tak_uid`/`tak_callsign`, `approval`, stages, `payload_format`,
  `content_sha256`, `tasking_key`, timestamps. Never edited. **Retrospective acks** are accepted, and C2 never re-delivers that id (Lapris plan §5). With store-only,
  the only commands that can have executed while C2 was unreachable are fast-path aborts and holds.
- **Display:**
  - The vehicle gets a "Direct TAK tasking" badge and command-timeline entries.
  - The `TAKM-` route is drawn in a distinct style, labeled with the TAK callsign, from the vehicle's report.
  - The direct-tasking enable state is shown (§10.5).
- **Conflict avoidance:** C2 reads `command_authority`, `active_tasking` and open `tak_direct` items before queueing
  anything (§11).
- **Gaps:** C2 raises an informational "possible unreported direct tasking" flag when its own TAK feed shows a
  tasking addressed to a vehicle whose direct tasking is **effective-enabled** and no report arrives within the
  IP-link timeout.

### 10.4 Supersede (same uid, changed payload)

1. **Lineage** = (`vehicle_id`, CoT `uid`). A new `tasking_key` in an existing lineage is a new tasking with
   `origin.tak.supersedes = [<previous id>]` (the immediate predecessor only; C2 builds the chain).
2. **Old not executing** (pending, accepted, stored, not started): the old one ends `CANCELLED(SUPERSEDED)` as soon as
   the new one is **received** (vehicle) or **registered** (C2). The new one goes through approval like any tasking.
   Approval of the old version is **not** inherited.
3. **Old executing:** an edit never replaces a running plan by itself (Lapris plan §3.1 rule 5). The new version is
   pending and the old one keeps running, marked `superseded_pending = true` in `MissionStatus`. When the new one is
   approved **and** started (`START_MISSION`/select+start), the old one ends `CANCELLED(SUPERSEDED)` at that moment.
   If the new one is rejected or expires, the old one keeps running and the lineage records the rejected edit.
4. **Old terminal** (completed, failed, aborted, rejected): the new one is a normal new tasking. `supersedes` is kept
   for lineage only.
5. **Ordering within a lineage uses CoT `time`** (and C2 receipt order as a tie-break). A version that arrives with an
   older `time` than the newest version already seen, and an unseen key, is `REJECTED(SUPERSEDED)` as stale. A
   known, already-superseded key re-arriving is a `duplicate`.
6. **C2-authored edits** (approve-with-modify, or an operator replanning a running TAK-originated mission) keep the
   lineage `uid` in CCP-1, so they supersede through the same rules on both sides.
7. **C2 review inbox behaviour:**
   - Items are grouped by lineage.
   - Old item `PENDING_REVIEW` → auto-closed as **SUPERSEDED**. That is not a rejection, so no decline goes to TAK.
   - The new item opens with a **diff** against the previous version (waypoints added, removed or moved, attribute
     changes). An empty diff after rounding is labeled "no-op edit (rounding)".
   - Old item approved/deployed and still running → the new item is labeled "edit of running mission <id>".
     Approving it produces a new C2 mission revision (ADR-006). On `c2v` it is delivered as `TAKM-<new key>` (same
     uid) with `supersedes`. Edits of C2-native `MSN-` missions follow the same rules with `MSN-` ids.
   - Approving a superseded item is refused (409 `SUPERSEDED`).
   - A re-send (same key) creates no item and increments a "re-sent ×n" counter.

### 10.5 Direct tasking enable switch (two inputs, both required)

| Input | Where | Default | Changed by |
|---|---|---|---|
| **C2 setting** `tak_direct_tasking` | C2 Vehicle Profile (registry row, ADR-004), delivered to the vehicle as `Command SET_TAK_DIRECT_TASKING {enabled, reason}` | `false` | Poseidon user with `COMMAND` on that vehicle (proposed: COMMANDER/ADMIN only, Q-D14), MFA + fresh auth, audited |
| **Vehicle-local** `[c2.tak] direct_tasking` | `vehicles/<id>.toml` (Lapris owns the exact key) | `false` | Vehicle config change (deploy-time) |

- **Effective = local AND last C2 setting received by the vehicle.** The vehicle persists the last C2 setting next to
  the dedupe ledger. Never received → `false`. Either input off → direct tasking off.
- **Safety fast path and the switch.** On Path B, the abort/hold fast path (§10.8) needs effective = on, because with
  the switch off the vehicle takes no TAK tasking. On Path A, the fast path does not depend on the switch.
- **What "off" means:**
  - New direct taskings are not admitted and are reported `REJECTED(TAK_DIRECT_DISABLED)`, so C2 still sees them.
  - Pending direct items end `CANCELLED(TAK_DIRECT_DISABLED)`.
  - An **executing** direct tasking is **not** stopped by the switch (proposed, Q-D15): stopping it is an explicit
    pause, abort or RTB.
  - TAK SA publishing and display ingest are unaffected; the switch covers tasking only.
- **Reporting.** `CapabilityReport.tak_direct` and every `Heartbeat` carry `tak_direct_state`:
  `{supported, local_enabled, c2_enabled, c2_setting_command_id, effective, changed_at}`. The ack for
  `SET_TAK_DIRECT_TASKING` is `COMPLETED` with the resulting `effective`; when the local input blocks it, the detail
  is `LOCAL_DISABLED`.
- **C2 UI.** The vehicle panel shows *C2 desired* (registry), *C2 applied* (vehicle-reported), *local*, and
  **effective**, with a warning when desired ≠ applied (not yet delivered) and a lock icon when local is off.
- Proposed `CommandKind` name: `SET_TAK_DIRECT_TASKING` (draft.2's Q-D9 floated `SET_TAK_DIRECT_ENABLED`).

### 10.6 SA publisher: the vehicle (new in draft.3)

- **Rule.** `sa_publisher = vehicle`. The vehicle publishes its own `a-f-*` SA to TAK through `lapris-c2-tak`. **C2
  does not publish vehicle SA**, which replaces proposal M1 and §7. This matches Lapris plan §3.3, mode `vehicle`.
- **What C2 still publishes:** mission routes (geometry-only copies of deployed CCP-1, with `__c2v` stripped for
  OPSEC), GeoChat, and replies for C2-terminated taskings.
- **Consistent icon.** `uid`, `callsign` and CoT type/SIDC come from the same vehicle config in both stacks (Lapris
  §3.3), so C2 can match the vehicle's TAK track to the registry row and avoid duplicate icons on its map.
- **Reporting.** `Heartbeat.sa_publisher_active` (bool) and `CapabilityReport.tak_direct.sa_publisher`.
- **Consequence: no TAK SA while a vehicle has no IP link to TAK** (for example a submerged UUV on acoustic). Whether C2
  should publish a clearly-marked *estimated* track in that case is open (Q-D18; default no).

### 10.7 Lapris positions (**approved** with the design by bit cloud, 2026-11-28)

| # | Position (Lapris) | Effect in this draft |
|---|---|---|
| P1 | The vehicle alone sends the TAK accept/decline for direct taskings; C2 alone for C2-terminated ones | §10.2 rule 5 (was Q-D2) |
| P2 | The vehicle honours a C2 `Cancel` of a pending or accepted direct tasking. While executing, a C2 cancel enters as an **Operator** command (the newest Operator command preempts, Lapris plan §3.1) | §4.3 `Cancel`, §11.1 (was Q-D3) |
| P3 | Path B takes **routes/points** plus **pause/resume/abort/RTB**. Everything needs approval **except abort and hold, which skip approval** (bit cloud: "Abort and hold may skip approval") | §10.8; Q-D4 closed |
| P4 | Same TAK server and groups as C2 by default, with **per-vehicle certs**. **C2 owns the sender allowlist** and delivers it to vehicles in config | Q-D7/Q-D8 closed. The production TAK server and CA are deferred (none exists yet, §10.9). Delivery mechanism: proposed `TakDirectPolicy` (allowlist version + entries) inside the `SET_TAK_DIRECT_TASKING` command or as a config artifact (Q-D19) |

### 10.8 Safety fast path: abort and hold from TAK skip approval (bit cloud, 2026-11-28)

**Scope.**
- Only TAK-originated `PAUSE`/`HOLD` and `ABORT_MISSION`, as the CCP-1 task form (`t-x-c2v-task`), on **both
  paths**.
- **Everything else still needs C2 operator approval:** `RESUME`, `RETURN_TO_BASE`, `GOTO_POINT`, `SET_*`, mission
  select/start, and **every mission/route**.
- **TAK `EMERGENCY` is never on the fast path (Q-D29 closed, Lapris §17 item 4).** It always needs approval, and it
  **never** enters the vehicle command port as Emergency priority (Lapris maps it below Emergency). Only abort and hold
  skip approval.
- **Post-abort action (Q-D28, item 3).** A fast-path `ABORT_MISSION` ends with the vehicle's configured **non-moving**
  post-abort action — `HOLD` or `SAFE_STATE`, set in `vehicles/*.toml` (`[c2.tak] post_abort`). A requested
  `post_action = RTB` or `RALLY` is **not** honoured on the fast path: the abort executes with the configured
  non-moving action, and the RTB/rally part becomes a separate item that needs approval. A fast-path command therefore
  never starts new motion toward a destination.

**Per-vehicle fast-path switch (Q-D28 closed, Lapris §17 item 1).** draft.4 proposed no off switch; **draft.5 adopts a
per-vehicle switch** `[c2.tak] safety_fast_path` in `vehicles/*.toml`, **default `true` (on)** (bit cloud approved abort/hold skipping approval; Q-D28). A vehicle may **report `false`** until it implements the fast path — **Lapris's M1 build reports `false`** because the fast path is not implemented yet — and **C2 must not `AUTO_RELEASE` an abort/hold while a vehicle reports `false`** (the item goes to the normal review inbox). It is advertised in
`CapabilityReport.tak_direct.safety_fast_path` and each `Heartbeat`. When **off**:
- **Path A:** C2 must **not** `AUTO_RELEASE`. The item goes to the normal review inbox (`PENDING_REVIEW`); it is not
  auto-executed.
- **Path B:** abort and hold lose the skip and are **stored only for C2 review** (never auto-executed).
- If a `SAFETY_FAST_PATH` command arrives anyway (e.g. a stale C2 release), the vehicle answers
  `REJECTED(GATE_REJECTED)` rather than executing a bypass the hull disabled.

**Rate limit (Q-D28, item 2).** `RATE_LIMITED` at **6 per minute per sender per vehicle** (not a single vehicle-wide 6),
sliding 60 s window, configurable as `[c2.tak] fast_path_rate_per_min`. **C2 enforces it on Path A**; the **vehicle
enforces it on Path B and also re-checks it on Path A** (defence in depth).

**Who may use it.**
- **Senders:** only senders on the C2-owned allowlist (P4), over an **authenticated TAK stream** (TLS 8089). Never from
  mesh multicast, and never on plaintext TCP 8087 outside dev.
- **Path B:** the vehicle's direct-tasking switch must be effective-on (§10.5) **and** `safety_fast_path` on.

**Execution.**
- **Path A:**
  - C2 creates the `TakRequest` directly in state `AUTO_RELEASED`; it never sits in `PENDING_REVIEW`.
  - C2 queues the `Command` at priority `FLASH` with `origin.source = TAK`, `approval.kind = SAFETY_FAST_PATH` and
    `approval.approver_id = <TAK sender uid>`.
  - The issuing principal is a dedicated C2 service principal (`tak-safety-fastpath`), not a Poseidon user. It holds
    only the right to issue these two kinds, so the MFA rule for `COMMAND` does not apply to it.
- **Path B:**
  - The vehicle executes immediately, even with C2 unreachable, through the Operator multiplexer.
  - It reports with `approval.kind = SAFETY_FAST_PATH`.
- **Both paths:**
  - Dedupe by `tasking_key` as usual, so a double arrival executes once.
  - Vehicle vetoes and the safety hierarchy still apply (Emergency > Operator): a fast-path hold never overrides
    `lapris-safety`.

**Safety implications (accepted by bit cloud, to be covered in the M4 safety review):**

| Implication | Mitigation |
|---|---|
| A spoofed or mistaken abort/hold stops a mission with no human check (denial of mission) | Allowlist + authenticated TLS stream only. Per-sender rate limit (proposed 6/min/vehicle). Immediate C2 alert. Resuming needs approval, so the worst case is a stopped vehicle, not a misdirected one |
| **Hold is not always safe** (UUV station-keeping in current or traffic, a UAV hovering on low battery, a USV holding in a channel) | Hold is vehicle-defined. The vehicle may veto or adapt it, e.g. surface instead of station-keeping. Vehicle contingencies (low battery, comms loss) keep running during a hold. Per-platform hold behaviour is documented in the vehicle profile |
| Abort during a critical phase (docking, recovery, near obstacles) | The vehicle's `lapris-command` vetoes and its safety layer decide timing; a veto is reported `REJECTED(SAFETY_VETO)` and audited |
| Two operators fighting (TAK holds, C2 resumes) | The newest Operator command wins (§11). Every flip is in the timeline. Repeated alternation raises an operator alert |
| Fast path while C2 is unreachable leaves C2 unaware | The vehicle's lossless report outbox, retrospective acks, and `command_authority` in the heartbeat. C2 shows "held by TAK <callsign> at <time>" when the link returns |

**How it is logged and audited.**
- **C2 `tak_audit`:** one append-only record per fast-path command. Fields:
  - raw CoT bytes + SHA-256, `tasking_key`, CoT type/uid/time;
  - TAK server id and the C2 TAK client cert thumbprint, sender uid/callsign/group, and the allowlist entry and
    version matched;
  - path(s) seen, `approval.kind = SAFETY_FAST_PATH`, the issuing principal;
  - every ack stage with vehicle time, the vehicle state at execution (position, active mission, item index, mode,
    from the next `StateReport`), and any veto;
  - the reply sent to TAK.
- Records are never edited. They are retained and exportable like other audit, and they are tagged
  `executed_without_approval = true`.
- **Vehicle:**
  - The decision and execution are written to the vehicle's own audit/observability log (Lapris ADR-0016 events) with
    the same `tasking_key`.
  - A `TakDirectTaskingReport` + acks go through the lossless outbox.
- **Post-hoc review (non-blocking):** every fast-path execution creates an "acknowledge" item in the C2 review inbox.
  An operator records that it was seen, with an optional note. It cannot undo anything and is not a precondition.
  Unacknowledged items stay highlighted.
- **Reporting:** a per-vehicle and per-sender count of fast-path uses appears in the audit export, for safety review.

### 10.9 TAK server status (bit cloud, 2026-11-28)

- **No TAK server exists yet.**
- **Dev and test** use **FreeTAKServer or OpenTAKServer in Docker** (dev compose profile only), with ATAK/WinTAK
  clients. Those clients are also how the tasking-key vectors get captured.
- **Production server and CA are deferred.** That covers the server product, the CA, cert issuance and groups. The
  design assumes only standard streaming TLS 8089 with mutual certs.
- **M1 needs no TAK server**: C2 authors CoT and sends it over the existing link.

## 11. Arbitration and precedence (C2-side handling only)

Vehicle-side gate and link arbitration are **Lapris's**. Lapris's stated rule (plan §3.1): there is **no ingress-based
"C2 always wins" at the actuator**. After their gates, C2-approved and direct-approved commands are equal, the newest
accepted Operator command preempts, and the command port keeps Emergency > Operator > Mission > Advisory. C2 aligns
with that and states only what C2 does.

### 11.1 What C2 does

1. **C2 safety-reducing commands are always sent**: `ABORT_MISSION`, `EMERGENCY`, `PAUSE/HOLD`, `RETURN_TO_BASE`. C2
   never blocks them because of an active direct tasking. They take effect as the **newest Operator command**, subject
   only to vetoes. Lapris honours a C2 cancel or abort of direct taskings (P2, approved). Abort and hold **from TAK**
   also skip approval on both paths (§10.8). That is the only approval-free path for TAK-originated items.
2. **C2 mission-changing commands** (`MissionUpload` with `STORE_AND_START`, `START_MISSION`, `SELECT_MISSION`,
   `GOTO_POINT`, `SKIP_TO_ITEM`, `SET_*`) while `command_authority.holder = TAK_DIRECT`: C2 warns and requires explicit
   operator confirmation, then sends with `preempts = [<active ref>]`. Without confirmation: HTTP 409
   `TAK_DIRECT_ACTIVE`.
3. **C2 never silently undoes a direct tasking** and never re-sends because one replaced its command. The operator sees
   `PREEMPTED_BY_TAK_DIRECT` and decides.
4. **Vehicle Emergency wins everything** (`lapris-safety`). C2 displays it.
5. **To stop direct tasking altogether**, use the switch in §10.5. It never aborts what is already running.

### 11.2 How C2 learns which link and which authority is active

- `Heartbeat.links[]` (C2 REST / SurfaceLink / acoustic / TAK_DIRECT state), `Heartbeat.command_authority`,
  `Heartbeat.tak_direct_state`, `Heartbeat.sa_publisher_active`, `StateReport.active_tasking`, and
  `Ack.received_via/seen_via`.
- When the vehicle is silent on all C2 links, authority is shown as *last known* with its age. Safety commands are still
  queued, to deliver when any C2 link returns.
- Lapris plan §3.2: a live TAK-direct session may count as comms-up for the vehicle's loss-of-comms posture. C2 shows
  "TAK link up, C2 link down" explicitly rather than "lost".

## 12. Change log

| Version | Date (EST) | Change |
|---|---|---|
| v1.0-draft.1 | 2026-11-28 23:14 | First draft: message catalog, staged acks, idempotency, transports, asks. |
| **v1.0-draft.2** | 2026-11-28 ~23:35 | **Dual-path TAK revision** (Lapris reported bit cloud's decision; not confirmed to Poseidon directly). Added: `Origin` (`c2 \| tak_direct`, `C2Channel`, `TakRef` with TAK uid/callsign, `Approval`) on missions, commands, acks and status (§3.3); one collision-free ID scheme (`CMD-<UUIDv7>`, `MSN-`, deterministic `TAK-`/`TAKM-` tasking key) (§3.1–3.2); cross-link dedupe ledger and the "dedupe/ack/report once" rules (§5.3, §10.2); `TakDirectTaskingReport` with lossless outbox (§4.8); `PENDING_APPROVAL` stage and gate/dual-path reason codes (§4.4); `Ack.origin/received_via/seen_via/duplicate`; `Heartbeat.links[]/command_authority`; `StateReport.active_tasking`; `CapabilityReport.tak_direct`; `Command.preempts`, `MissionUpload.supersedes`; C2 visibility (§10.3) and C2-side precedence (§11). Recorded Lapris's in-principle agreements (§8, §9). Field names checked against Lapris's (`command_id`, `position_sigma_m`, `fix_source`, `CapabilityReport`); no renames needed. `message_id` moves to UUIDv7. |
| **v1.0-draft.3** | 2026-11-28 ~23:50 | **Lapris review of draft.2, plus bit cloud's CoT-payload direction (relayed by Lapris).**<br>**(a) CoT as a first-class payload:** `payload_format = json \| cot` on `MissionUpload`, `Command`, `Ack`, status and reports. c2v CoT Profile CCP-1 for missions (`b-m-r` + `__c2v` extension) and commands (`t-x-c2v-task` + `__c2v/task`). Hash/ID rules, C2 pre-send validation incl. a round-trip parity gate, ack references, JSON↔CCP-1 mapping table with the lossy items, parity vectors, new C2 components (§6). Replaces "the vehicle never sees CoT".<br>**(b) Tasking key v2** = uid + SHA-256 of the CTP-1 canonical payload, excluding time/start/stale. Normalization rules and the v2 vector plan (§3.2). `c2v-tak-v1` is withdrawn.<br>**(c) Supersede semantics** (same uid, changed payload): `SUPERSEDED` reason, `supersedes`/`superseded_by`, the executing-predecessor rule, review-inbox grouping and diff (§10.4). `DUPLICATE_TASKING` is withdrawn.<br>**(d) Direct-tasking enable switch:** C2 setting + `SET_TAK_DIRECT_TASKING` command AND vehicle `[c2.tak]` (default off). Both inputs and the effective state are in `CapabilityReport`/`Heartbeat`, and the C2 UI shows them (§10.5).<br>**(e) `sa_publisher = vehicle`:** C2 no longer publishes vehicle SA (§10.6).<br>**(f) Lapris field names adopted:** `origin.ingress` (C2 \| TAK_DIRECT), `origin.source` (POSEIDON_UI \| API \| TAK \| TAK_DIRECT), `tak_uid`, `tak_callsign`, `approval_id`; C2 reuses vehicle ids on approval (§3.1, §3.3).<br>**(g) Precedence** aligned to Lapris (newest Operator command, no ingress priority at the actuator) (§11).<br>**(h) Lapris positions P1–P4** recorded as proposals pending bit cloud (§10.7).<br>**(i) Shared library** (bit cloud via Lapris): a standalone, robot-agnostic repo (proposed `bitcloud-labs/c2v`) replaces the shared schema submodule. Layout, Rust/Kotlin(pbandk, KMP)/Swift bindings with buf codegen, SemVer tied to the contract major, profile versioning, vectors in every consumer's CI, ownership proposal, and the C2 move/stay split (§8). The neutral CoT extension `__c2v` replaces `__poseidon` (C2 draft) and `__lapris` (Lapris draft); the profile is renamed CCP-1 / `c2v_cot_1`.<br>**(j) Questions:** Q-D2/D3/D4/D7/D8 → proposed (pending bit cloud); Q-D5 → replaced by key v2 (pending captures); Q-D9 → designed. Q-D6 reframed for the library. New Q-D10–Q-D27. |
| **v1.0-draft.4 (approved)** | 2026-11-28 ~23:59 | **Design approved by bit cloud** (directly to Poseidon), with his conditions applied.<br>**Provenance:** dual-path, CoT as a payload, the library `bitcloud-labs/c2v` and `__c2v` change from "relayed by Lapris" to **confirmed**. Lapris P1–P4 approved, with P3 amended.<br>**(1) Store-only:** two-person/two-identity approval **removed everywhere**. With C2 unreachable, direct taskings are **stored only** and never executed without approval. `VEHICLE_TWO_IDENTITY` removed and its proto number reserved (§3.3, §10.3).<br>**(2) Safety fast path:** abort and hold from allowlisted TAK senders skip approval on both paths. Post-abort action is limited to non-moving; resume and everything else still need approval. Adds safety implications, audit, a post-hoc acknowledge item, `SAFETY_FAST_PATH` approver kind and the `RATE_LIMITED` reason (§10.8).<br>**(3) TAK server:** none exists yet; dev/test on FreeTAKServer or OpenTAKServer in Docker; production server and CA deferred (§10.9).<br>**(4) Library:** in-house/private, license deferred (§8).<br>**(5) Kotlin vectors:** Lapris's rule that every Kotlin path passes the golden vectors bit-identically (§8.6.1).<br>**(6) Questions:** closed Q-D1–D4, D6–D9, D22; D5 reduced to a capture task; added Q-D28–D29. |
| **v1.0-draft.5** | 2026-11-29 ~04:40 | **Lapris §17 interface input folded during the approved M0/M1 build (t8u).** (1) Split `payload_formats` into `mission_payload_formats` / `command_payload_formats` so `cot:c2v_cot_1` for missions does not authorize CCP-1 commands (§4.1, item 5). (2) Added `safety_fast_path` / `fast_path_rate_per_min` / `post_abort_action` to `CapabilityReport.tak_direct` (§4.1, item 6). (3) `PAUSE`/`HOLD` clarified as distinct wire values that are semantic aliases (§4.3, item 10). (4) **Q-D28 closed:** per-vehicle `[c2.tak] safety_fast_path` switch, default on, with off-behaviour; `RATE_LIMITED` 6/min per sender per vehicle; post-abort `HOLD`/`SAFE_STATE` from `vehicles/*.toml` (§10.8). (5) **Q-D29 closed:** TAK `EMERGENCY` never on the fast path, never Emergency priority (§10.8). (6) New §14 records M1 REST readiness, id-reuse confirmations, and the shared-library tags. No policy bit cloud had not already approved. |
| **v1.0-draft.5 r1** | 2026-11-29 ~05:05 | **M1-A reconciliation** against Lapris crate `lapris-c2-contract` (branch `feat/tak-m1-c2v-intake`), **local only — nothing pushed**. (1) M1 staged acks ride the **legacy** `POST /api/v1/commands/{id}/ack`; the `…/vehicles/{id}/acks`, `GET …/missions/pending` and `POST …/capabilities` endpoints move to **M2** (§5.4, §14). (2) A staged ack = legacy `{success, detail}` plus `stage, reason, duplicate, ref_id, ref_kind, payload_format, content_sha256, seen_via`; there is **no `VALIDATED` stage**, and C2 decoding **ignores unknown fields** (§4.4). (3) `content_sha256` JSON binding: 64 hex chars, optional `0x`, case-insensitive, SHA-256 of the **unescaped** `document`/`commandJson` string (§6.5). (4) Claim-row additive camelCase fields `payloadFormat, wireProfile, contentSha256, document, refKind, taskingKey, messageId`, with defaults and a format/profile mismatch → `VALIDATION_FAILED`; `refKind` ∈ {command, mission_upload, mission}, `cancel` → `UNSUPPORTED_CAPABILITY` (§5.4). (5) Command payload profile is a distinct id `json:c2v_cmd_1` in `command_payload_formats` (missions keep `json:lapris_json`; deprecated `payload_formats` mirrors both); C2 stamps `c2v_cmd_1` on new command rows, accepts `lapris_json` only as a deprecated command-row alias, and a json mission with `c2v_cmd_1` → `VALIDATION_FAILED` (§4.1, §5.4). (6) **`safety_fast_path` keeps its approved default `true`** (Q-D28); a vehicle reports `false` until it implements the fast path (Lapris M1 does), and C2 must **not** `AUTO_RELEASE` while a vehicle reports `false` (§10.8). (7) A legacy row with an unknown `type` is dropped silently; a row carrying `payloadFormat` with an unknown command → `UNSUPPORTED_CAPABILITY` (§5.4). (8) Dedupe ledger cap **4096**, retention **3600 s**; it stores `taskingKey` but does **not** compute it; the `DUPLICATE_TASKING` reason is **removed**; mission `ACCEPTED` = **stored, not started**; `STORE_AND_START` is **not implemented** in M1 (§4.4, §5.1, §5.3). (9) gRPC `CommandAck` stays legacy `{command_id, success, detail}` — recorded as an **M2 gap** (§7, §14). |
| **v1.0-draft.5 r2** | 2026-11-29 ~10:25 | **rustak transport** (bit cloud, t16u). The Bit Cloud Labs fork of upstream `tesorrells/RusTAK` (`rustak` 0.1.1, MIT) is the Rust-side TAK transport for M2 and Path B (TLS 8089 with mTLS, dev 8087, UDP multicast 239.2.3.1:6969). `c2v` stays the only CoT/CCP-1 encoder and decoder; rustak hands raw bytes to `c2v` and its `xmltree` builders are not used for tasking. Pin the fork by git rev or tag in Cargo, never crates.io. C2 (Kotlin) does not use rustak. The crate is vehicle-agnostic. Records the intended repo `bitcloud-labs/RusTAK`, the upstream `main` SHA `c2664f35bab8c7761a889efb7a47ea93cc8a7134`, and the crates.io 0.1.1 provenance SHA `c7107812800a41c1c95ac82181f03df9004e7742` (same tree). Lists fork gaps: server-side listener, TAK protobuf v1, reconnect/backoff, PKCS12 cert loading, and streaming framing for multiple events per TCP read (§7.1, §1, §8.5, §9 ask 15, §10.1). The fork was approved but not yet created when this revision was written. |

## 13. Open questions

### 13.1 Closed by bit cloud's design approval (2026-11-28)

| Q | Topic | Resolution |
|---|---|---|
| Q-D1 | Confirm dual-path and when Path B may act without C2 | **Closed.** Dual-path is confirmed. With C2 unreachable, direct taskings are **stored only** and never executed without C2 approval. There is no two-person path. Abort/hold are the exception (§10.3, §10.8) |
| Q-D2 | Who replies to TAK | **Closed:** P1 approved (§10.2 rule 5) |
| Q-D3 | C2 cancel of direct taskings | **Closed:** P2 approved |
| Q-D4 | Path B scope and the abort/hold gate bypass | **Closed:** P3 approved. Abort and hold skip approval on both paths; everything else needs approval (§10.8) |
| Q-D6 | Shared schema ownership | **Closed:** standalone in-house library `bitcloud-labs/c2v`, private, license deferred. The CODEOWNERS rule was approved with the design. Release logistics moved to Q-D25 |
| Q-D7 | Same TAK server/groups | **Closed:** P4 approved. The actual server and CA are deferred (no TAK server yet, §10.9) |
| Q-D8 | Shared sender allowlist | **Closed:** P4 approved (C2 owns it, delivered to vehicles). Delivery mechanism: Q-D19 |
| Q-D9 | C2 "direct disabled" switch | **Closed:** designed and approved (§10.5) |
| Q-D28 | Safety fast-path tuning | **Closed (draft.5):** per-vehicle `[c2.tak] safety_fast_path` switch, **default on** (approved), with off-behaviour (§10.8); a vehicle reports `false` until it implements the fast path (Lapris M1 does), and C2 must not `AUTO_RELEASE` while a vehicle reports `false`; `RATE_LIMITED` = 6/min per sender per vehicle, configurable; post-abort `HOLD`/`SAFE_STATE` from `vehicles/*.toml`. Adopts Lapris §17 items 1–3. |
| Q-D29 | TAK `EMERGENCY` on the fast path | **Closed (draft.5):** no. `EMERGENCY` always needs approval and never enters as Emergency priority (§10.8). Adopts Lapris §17 item 4. |
| Q-D22 | Extension name and aliases | **Closed:** `__c2v` approved. `__lapris`/`__poseidon` decode aliases only behind a prototype flag, removed at library 1.0 |
| Q-D5 | Tasking-key inputs | **Replaced** by key v2 (approved). Remaining is a **task**, not a question: capture real ATAK/WinTAK events against a Docker FreeTAKServer/OpenTAKServer for the vectors |

### 13.2 Deferred by bit cloud (not blocking M0/M1)

- **Production TAK server and CA.** Which product (official TAK Server, FreeTAKServer, OpenTAKServer), who runs the
  CA, and how certs are issued. Dev/test uses FreeTAKServer or OpenTAKServer in Docker.
- **License of the `c2v` library.** It is in-house and private until bit cloud decides.

### 13.3 Still open

- **Q-D10** CTP-1 coordinate precision: 7 dp (≈1.1 cm) or 6 dp? A coarser grid causes fewer "no-op edit" supersedes
  but merges real micro-edits.
- **Q-D11** Exclude `remarks` from the tasking key (proposed: yes, so remarks never execute)? Does any team put
  instructions in remarks?
- **Q-D12** Default `payload_format` per vehicle once both work: keep `json` and use `cot` on request, or make `cot` the
  default for TAK-originated missions?
- **Q-D13** Link `hae` convention for depth vehicles in CCP-1 (`9999999` unknown, proposed) vs a negative hae for depth.
- **Q-D14** Who may toggle `SET_TAK_DIRECT_TASKING`: any `COMMAND` holder with MFA, or COMMANDER/ADMIN only (proposed)?
- **Q-D15** Disable semantics: proposed "reject new, cancel pending (incl. stored), leave executing running".
- **Q-D16** CCP-1 command CoT type name (`t-x-c2v-task` proposed). Verify against FreeTAKServer/OpenTAKServer in dev,
  and against the production server once chosen.
- **Q-D17** Path B and a TAK client that sends the `__c2v` mission form: ignore and strip (proposed), or honour it from
  allowlisted senders?
- **Q-D18** SA for vehicles with no IP link to TAK: no TAK track (proposed default), or a C2-published estimated track?
- **Q-D19** Allowlist delivery mechanism: inside `SET_TAK_DIRECT_TASKING` as `TakDirectPolicy`, or a separate config
  artifact with a version in `CapabilityReport`?
- **Q-D20** Lapris CCP-1 decoder scope for M1: missions only (proposed), or commands too?
- **Q-D21** Should C2 show a vehicle as "reachable via TAK" when only a TAK-direct session is up, and hold back C2-link
  loss alerts?
- **Q-D23** Does `lapris_json` belong in the library (proposed: profile module co-owned by Lapris)?
- **Q-D24** Kotlin proto codegen: `pbandk` (ADR-007) or Wire? It must meet the bit-identical rule (§8.6.1) on all KMP
  targets.
- **Q-D25** Private distribution channel (GitHub Packages / private cargo registry / SwiftPM), who cuts releases, and
  which CI publishes.
- **Q-D26** Swift binding timing for the iOS client.
- **Q-D27** Skew window: is "current + previous contract minor" enough for fielded robots?
(Q-D28 and Q-D29 are closed in §13.1 as of draft.5.)

## 14. draft.5 changes and M1 kickoff (Lapris §17), with build status

M0 (shared library) and M1 (C2 CoT authoring) were built on the box under bit cloud's
go-ahead (t8u), **local only — nothing pushed, no PRs**. Per-item resolutions:

1. **Fast-path off switch** — adopted. `[c2.tak] safety_fast_path`, per vehicle, **default on** (approved); a vehicle may report `false` until it implements the fast path (Lapris M1 reports `false`), and C2 must not `AUTO_RELEASE` while a vehicle reports `false`; off ⇒ no Path A `AUTO_RELEASE`, Path B abort/hold stored-only for review, stray `SAFETY_FAST_PATH` ⇒ `REJECTED(GATE_REJECTED)` (§10.8).
2. **Rate limit** — adopted. `RATE_LIMITED` = 6/min **per sender per vehicle** (not vehicle-wide), sliding 60 s, configurable (`[c2.tak] fast_path_rate_per_min`). C2 enforces Path A; vehicle enforces Path B and re-checks Path A (§10.8).
3. **Post-abort action** — confirmed. `HOLD` or `SAFE_STATE` from `vehicles/*.toml`; fast-path `RTB`/`RALLY` is a separate approval-gated item (§10.8).
4. **TAK `EMERGENCY`** — confirmed off the fast path and never Emergency priority (§10.8, Q-D29).
5. **Split mission/command format capability** — adopted. `mission_payload_formats` vs `command_payload_formats` (§4.1). C2 will not send `PAYLOAD_COT` commands unless `command_payload_formats` lists `cot:c2v_cot_1`.
6. **Fast-path capability fields** — added to `CapabilityReport.tak_direct` (§4.1) and the proto (`proto/c2v/v1/capability.proto`).
7. **M1 REST readiness (amended draft.5 r1, M1-A item 1).** The shared `MissionUpload`/claim row carries `payload_format` + `wire_profile` + `content_sha256` + `document` + the additive camelCase fields (§4.2, §5.4). **For M1, staged acks ride the legacy `POST /api/v1/commands/{id}/ack`** (backward-compatible body, §4.4); the richer `POST /api/v1/vehicles/{id}/acks`, `GET /api/v1/vehicles/{id}/missions/pending` and `POST /api/v1/vehicles/{id}/capabilities` endpoints are **deferred to M2**. M1 uses an **in-process `CapabilityReport`**; a POSTed report is an **M2** requirement. **Confirmed:** the existing Ktor claim/lease path reuses the same `command_id` / `mission_id` and only re-stamps a new `message_id` on re-claim (`CommandRoutes.kt` sets `status=SENT`, keeps `id`); M1 keeps this, which is the fix for double-execute.
8. **No id reuse for different bytes** — **confirmed.** A `MSN-` / `CMD-` id is immutable per revision (ADR-006); a changed document is a new id. C2 stores `order_bytes` + `content_sha256` once and redeploys the stored bytes; it never re-mints bytes under an existing id. A typo'd-hash retry is **not** supported under the same id — correct a bad authoring by issuing a new id. So Lapris may safely reject a digest change under an existing id (`DIGEST_MISMATCH` / `STATE_CONFLICT`).
9. **Proto-only tag** — cut: `c2v-proto-v0.1.0` at `/workspace/poseidon/code/c2v` (`proto/c2v/v1/*.proto`, protoc-validated). Lapris can start M1-A DTOs from it.
10. **`PAUSE` vs `HOLD`** — **distinct wire values, semantic aliases** for one vehicle-defined hold (§4.3). Both accepted and advertised; mapping both to `Pause` (as Lapris M1 does) is correct.
11. **`c2v-cot` + vectors tag** — cut: `c2v-cot-v1.0.0-alpha.0` at `/workspace/poseidon/code/c2v` (Rust crate + Kotlin module + `vectors/`). Vectors are **synthetic** `b-m-r` for now; real ATAK/WinTAK captures still required before freeze (Q-D5).

**Lapris M1-A status (relayed):** on branch `feat/tak-m1-c2v-intake` in `bitcloud-labs/lapris` (pushed, no PR). It advertises only `json:lapris_json` and rejects CoT with `UNSUPPORTED_PAYLOAD_FORMAT` until the goldens pass — consistent with item 5 (split capability) and the M1-B sequencing.

### 14.1 draft.5 r1 — M1-A reconciliation (Lapris `lapris-c2-contract`)

Reviewed the pushed crate (branch `feat/tak-m1-c2v-intake`, no PR) and reconciled it into this doc and the local C2 M1 module/tests. **Local only — nothing pushed, no PRs.** What this revision pins:

1. **Ack endpoint.** M1 staged acks use the **legacy `POST /api/v1/commands/{id}/ack`**. `…/vehicles/{id}/acks`, `GET …/missions/pending`, `POST …/capabilities` → **M2**. M1 reads capability **in-process**; a POSTed `CapabilityReport` is M2 (§4.1, §4.4, §14 item 7).
2. **Staged ack shape.** Legacy `{success, detail}` + `stage, reason, duplicate, ref_id, ref_kind, payload_format, content_sha256, seen_via`. **No `VALIDATED` stage.** C2's decoder **ignores unknown fields** (§4.4).
3. **`content_sha256`.** 64 hex, optional `0x`, case-insensitive, SHA-256 of the **unescaped** `document`/`commandJson` string — matches `lapris-c2-contract::digest::verify_content_sha256` (§6.5).
4. **Claim row.** Additive camelCase fields with defaults; format/profile mismatch → `VALIDATION_FAILED`; `refKind` ∈ {command, mission_upload, mission}; `cancel` → `UNSUPPORTED_CAPABILITY` (§5.4).
5. **Command profile.** `json:c2v_cmd_1` for commands, `json:lapris_json` for missions, deprecated `payload_formats` mirrored (§4.1). Commands in scope: `PAUSE, HOLD, RESUME, ABORT_MISSION, RETURN_TO_BASE`.
6. **`safety_fast_path` default stays `true`** (approved, Q-D28). A vehicle reports `false` until it implements the fast path — **Lapris M1 reports `false`** — and **C2 must not `AUTO_RELEASE` while a vehicle reports `false`** (§10.8) — covered by a C2 test.
7. **Legacy rows.** Unknown `type` dropped silently; `payloadFormat` + unknown command → `UNSUPPORTED_CAPABILITY` (§5.4).
8. **Ledger.** Cap **4096**, retention **3600 s**; stores `taskingKey`, does not compute it; **no `DUPLICATE_TASKING`**; mission `ACCEPTED` = stored, not started; no `STORE_AND_START` in M1 (§4.4, §5.1, §5.3).
9. **gRPC `CommandAck`** stays legacy `{command_id, success, detail}` — **M2 gap** (§7).

**What Lapris still has to change (relayed back):**
- **Resolved at Lapris @ 1c44689:** `command_payload_formats` now advertises **`json:c2v_cmd_1`** (missions stay `json:lapris_json`), and the deprecated `payloadFormats` lists both. The earlier M1-A snapshot emitted `json:lapris_json` for commands; that is fixed. All of `capability.rs` (split lists, `safetyFastPath=false`, `fastPathRatePerMin=6`, `postAbortAction=HOLD`) matches this doc.
- **Command-row alias:** C2 accepts `lapris_json` on a legacy command row only as a deprecated alias and always stamps `c2v_cmd_1` on new command rows; confirm Lapris drops the alias at M2.
- Confirm the staged ack is posted on the **legacy `commands/{id}/ack`** route for M1 (the crate models the ack body but the route wiring lives in the Poseidon-adapter; C2 now accepts the staged body there).
- gRPC `CommandAck` upgrade to the staged shape is the shared **M2** item.

### 14.2 draft.5 r2 — rustak transport (bit cloud, t16u)

bit cloud approved adopting `rustak` and forking it under `bitcloud-labs` (t16u, 2026-11-29). Design is in §7.1.
The fork had not yet been created when this revision was written; the `c2v` copy of this interface at
`/workspace/poseidon/code/c2v/c2-vehicle-interface.md` must be synced to draft.5 r2 after this edit (this file
is the working copy; do not edit `code/c2v` from a parallel push).
