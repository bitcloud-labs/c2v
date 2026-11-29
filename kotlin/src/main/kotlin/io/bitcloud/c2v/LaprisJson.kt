package io.bitcloud.c2v

import org.json.JSONObject

/** lapris_json profile decoder -> NormalizedPlan (spec §6.2, §6.8). */
object LaprisJson {
    fun decode(json: String): NormalizedPlan {
        val v = JSONObject(json)
        val defSpeedKts = v.optDouble("default_speed_kts", 0.0)
        val defDepth = v.optDouble("default_depth_m", 0.0)
        val defRadius = 10.0

        val track = v.getJSONObject("track")
        val wps = track.getJSONArray("waypoints")
        val waypoints = ArrayList<PlanWaypoint>()
        for (i in 0 until wps.length()) {
            val wp = wps.getJSONObject(i)
            val pos = wp.getJSONObject("position")
            val speedKts = wp.optDouble("speed_kts", 0.0).let { if (it > 0.0) it else defSpeedKts }
            waypoints.add(PlanWaypoint(
                id = wp.optString("id", ""),
                lat = pos.getDouble("latitude_deg"),
                lon = pos.getDouble("longitude_deg"),
                verticalM = pos.optDouble("depth_m", defDepth),
                speedMps = speedKts * Plan.KTS_TO_MPS,
                radiusM = wp.optDouble("radius_m", defRadius),
                behavior = Plan.normEnum(wp.optString("behavior", "Transit")),
                loiterS = wp.optLong("loiter_secs", 0L),
            ))
        }
        val c = v.getJSONObject("constraints")
        val ct = v.optJSONObject("contingency")
        return NormalizedPlan(
            vehicleId = v.optString("vehicle_id", ""),
            missionType = Plan.normEnum(v.optString("mission_type", "Custom")),
            verticalRef = "DEPTH_DOWN",
            waypoints = waypoints,
            maxVerticalM = c.optDouble("max_depth_m", 0.0),
            minVerticalM = c.optDouble("min_depth_m", 0.0),
            maxSpeedMps = c.optDouble("max_speed_kts", 0.0) * Plan.KTS_TO_MPS,
            maxDurationS = c.optLong("max_duration_secs", 0L),
            maxCommsBlackoutS = c.optLong("max_comms_blackout_secs", 0L),
            minBatteryRtbPct = c.optDouble("min_battery_rtb_pct", 0.0).toLong(),
            minBatteryAbortPct = c.optDouble("min_battery_abort_pct", 0.0).toLong(),
            onCommsLoss = ct?.optString("on_comms_loss")?.let { Plan.normEnum(it) } ?: "",
            onLowBattery = ct?.optString("on_low_battery")?.let { Plan.normEnum(it) } ?: "",
        )
    }
}
