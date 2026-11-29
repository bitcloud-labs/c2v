package io.bitcloud.c2v

/** Vehicle-agnostic domain types (spec §2, §6). SI units everywhere. */
enum class VerticalRef(val wire: String) {
    DEPTH_DOWN("DEPTH_DOWN"),
    ALTITUDE_HAE("ALTITUDE_HAE"),
    ALTITUDE_AGL("ALTITUDE_AGL"),
    NONE("NONE");
}

data class Wgs84(val latDeg: Double, val lonDeg: Double, val verticalM: Double? = null)

data class Waypoint(
    val id: String,
    val position: Wgs84,
    val cotLinkType: String,
    val behavior: String,
    val speedMps: Double? = null,
    val radiusM: Double? = null,
    val loiterS: Long? = null,
)

data class Defaults(val speedMps: Double, val verticalM: Double, val radiusM: Double)

data class Constraints(
    val maxVerticalM: Double,
    val minVerticalM: Double,
    val maxSpeedMps: Double,
    val maxDurationS: Long,
    val maxCommsBlackoutS: Long,
    val minBatteryRtbPct: Long,
    val minBatteryAbortPct: Long,
)

data class Keepout(
    val id: String, val kind: String, val category: String,
    val lat: Double, val lon: Double, val radiusM: Double,
    val positionSigmaM: Double? = null, val version: String,
)

data class ZoneRef(val kind: String, val id: String)

data class Contingency(
    val onCommsLoss: String, val onLowBattery: String, val onGeofenceBreach: String,
    val onSensorFault: String, val onNavDegraded: String,
    val maxCommsBlackoutS: Long, val rtbBatteryPct: Long, val abortBatteryPct: Long,
    val rally: Wgs84? = null, val recovery: Wgs84? = null,
)

data class RouteAttrs(
    val method: String? = null, val direction: String? = null,
    val routetype: String? = null, val order: String? = null,
)

data class MissionDoc(
    val missionId: String,
    val uid: String,
    val vehicleId: String,
    val missionType: String,
    val verticalRef: VerticalRef,
    val missionName: String,
    val defaults: Defaults,
    val waypoints: List<Waypoint>,
    val constraints: Constraints,
    val zoneRefs: List<ZoneRef> = emptyList(),
    val keepouts: List<Keepout> = emptyList(),
    val contingency: Contingency? = null,
    val time: String,
    val start: String,
    val stale: String,
    val routeAttrs: RouteAttrs = RouteAttrs(),
)

data class CommandDoc(
    val commandId: String,
    val uid: String,
    val kind: String,
    val target: String,
    val missionId: String? = null,
    val priority: String,
    val time: String,
    val start: String,
    val stale: String,
    val params: Map<String, String> = emptyMap(), // emitted sorted by name
)
