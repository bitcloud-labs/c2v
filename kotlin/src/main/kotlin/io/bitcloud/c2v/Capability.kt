package io.bitcloud.c2v

/** Capability + fast-path policy (spec §4.1, §10.5, §10.8; draft.5 items 5, 6). */
enum class PostAbortAction { HOLD, SAFE_STATE }

/** item 5: mission and command payload formats advertised separately. */
data class PayloadCapability(
    val missionPayloadFormats: List<String>,
    val commandPayloadFormats: List<String>,
)

/** item 6: fast-path fields on CapabilityReport.tak_direct. */
data class TakDirectCapability(
    val supported: Boolean = false,
    val localEnabled: Boolean = false,
    val c2Enabled: Boolean = false,
    val effective: Boolean = false,
    val safetyFastPath: Boolean = true,          // item 6 / Q-D28: approved default ON; a vehicle reports false until it implements the fast path
    val fastPathRatePerMin: Int = 6,             // item 2: per sender per vehicle
    val postAbortAction: PostAbortAction = PostAbortAction.HOLD, // item 3
    val saPublisherVehicle: Boolean = true,
)
