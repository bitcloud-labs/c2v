package io.bitcloud.c2v

/** NormalizedPlan: the single decoder output both decoders must produce (§6.6, §6.9). */
object Plan {
    const val KTS_TO_MPS = 0.514444

    fun normEnum(raw: String): String = when (val r = raw.trim()) {
        "AreaSurvey" -> "AREA_SURVEY"
        "CorridorSearch" -> "CORRIDOR_SEARCH"
        "TargetReacquire" -> "TARGET_REACQUIRE"
        "EnvironmentalMonitoring" -> "ENV_MONITORING"
        "InfrastructureInspection" -> "INFRA_INSPECTION"
        "AswPatrol" -> "ASW_PATROL"
        "Transit" -> "TRANSIT"
        "StationKeep" -> "STATION_KEEP"
        "Custom" -> "CUSTOM"
        "Loiter" -> "LOITER"
        "Surface" -> "SURFACE"
        "Dive" -> "DIVE"
        "Inspect" -> "INSPECT"
        "Sample" -> "SAMPLE"
        "Relay" -> "RELAY"
        "Continue" -> "CONTINUE"
        "Hold" -> "HOLD"
        "ReturnToBase" -> "RTB"
        "Rally" -> "RALLY"
        "Abort" -> "ABORT"
        "EmergencySurface" -> "EMERGENCY_SURFACE"
        else -> r.uppercase().replace(' ', '_').replace('-', '_')
    }
}

data class PlanWaypoint(
    val id: String, val lat: Double, val lon: Double, val verticalM: Double,
    val speedMps: Double, val radiusM: Double, val behavior: String, val loiterS: Long,
)

data class NormalizedPlan(
    val vehicleId: String,
    val missionType: String,
    val verticalRef: String,
    val waypoints: List<PlanWaypoint>,
    val maxVerticalM: Double,
    val minVerticalM: Double,
    val maxSpeedMps: Double,
    val maxDurationS: Long,
    val maxCommsBlackoutS: Long,
    val minBatteryRtbPct: Long,
    val minBatteryAbortPct: Long,
    val onCommsLoss: String,
    val onLowBattery: String,
) {
    fun canonical(): String {
        val sb = StringBuilder()
        sb.append("vehicle_id=$vehicleId\n")
        sb.append("mission_type=$missionType\n")
        sb.append("vertical_ref=$verticalRef\n")
        waypoints.forEachIndexed { i, w ->
            sb.append("wp$i=${w.id}|${Fmt.fmtFixed(w.lat,7)}|${Fmt.fmtFixed(w.lon,7)}|")
            sb.append("${Fmt.fmtFixed(w.verticalM,2)}|${Fmt.fmtFixed(w.speedMps,3)}|")
            sb.append("${Fmt.fmtFixed(w.radiusM,2)}|${w.behavior}\n")
            sb.append("wp${i}_loiter=${w.loiterS}\n")
        }
        sb.append("max_vertical_m=${Fmt.fmtFixed(maxVerticalM,2)}\n")
        sb.append("min_vertical_m=${Fmt.fmtFixed(minVerticalM,2)}\n")
        sb.append("max_speed_mps=${Fmt.fmtFixed(maxSpeedMps,3)}\n")
        sb.append("max_duration_s=$maxDurationS\n")
        sb.append("max_comms_blackout_s=$maxCommsBlackoutS\n")
        sb.append("min_battery_rtb_pct=$minBatteryRtbPct\n")
        sb.append("min_battery_abort_pct=$minBatteryAbortPct\n")
        sb.append("on_comms_loss=$onCommsLoss\n")
        sb.append("on_low_battery=$onLowBattery\n")
        return sb.toString()
    }
}
