# Compatibility

| Library release | Contract | CoT profile | Tasking key | NFC (Unicode) | Notes |
|---|---|---|---|---|---|
| 1.0.0-alpha.0 | 1.0 | c2v_cot_1 (CCP-1) | c2v-tak-key-v2 | JVM platform (KMP tables TODO) | M0 groundwork. Rust + Kotlin/JVM pass goldens bit-for-bit. |

Minimum consumer versions known to pass the vectors: Poseidon C2 (this M1 patch),
Lapris (M1-B, pending the `c2v-cot` tag). Real ATAK/WinTAK captures still required
before the tasking-key vectors are frozen (Q-D5).
