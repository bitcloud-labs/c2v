package io.bitcloud.c2v

import org.w3c.dom.Element

/** CCP-1 b-m-r decoder -> NormalizedPlan (spec §6.6 step 4, §6.9). */
object Decode {
    private fun attrs(e: Element): Map<String, String> {
        val m = LinkedHashMap<String, String>()
        val a = e.attributes
        for (i in 0 until a.length) m[a.item(i).nodeName] = a.item(i).nodeValue
        return m
    }
    private fun d(m: Map<String, String>, k: String): Double? = m[k]?.toDoubleOrNull()
    private fun l(m: Map<String, String>, k: String): Long? = m[k]?.toLongOrNull()

    fun decodeMissionCcp1(xml: ByteArray): NormalizedPlan {
        val doc = Cot.parse(xml)
        val root = doc.documentElement
        if (Cot.localName(root) != "event" || root.getAttribute("type") != "b-m-r")
            throw CotException("expected b-m-r")

        val geo = ArrayList<Pair<Double, Double>>()
        for (link in Cot.descendants(doc, "link")) {
            val lt = link.getAttribute("type")
            if (lt == "b-m-p-w" || lt == "b-m-p-c") {
                val parts = link.getAttribute("point").split(",")
                if (parts.size >= 2) {
                    val lat = parts[0].trim().toDoubleOrNull() ?: throw CotException("invalid_coord")
                    val lon = parts[1].trim().toDoubleOrNull() ?: throw CotException("invalid_coord")
                    geo.add(lat to lon)
                }
            }
        }
        val mission = Cot.descendants(doc, "mission").firstOrNull()?.let { attrs(it) } ?: emptyMap()
        val defaults = Cot.descendants(doc, "defaults").firstOrNull()?.let { attrs(it) } ?: emptyMap()
        val wpAttrs = Cot.descendants(doc, "wp").map { attrs(it) }
        val constraints = Cot.descendants(doc, "constraints").firstOrNull()?.let { attrs(it) } ?: emptyMap()
        val contingency = Cot.descendants(doc, "contingency").firstOrNull()?.let { attrs(it) } ?: emptyMap()

        val defSpeed = d(defaults, "speed_mps") ?: 0.0
        val defVert = d(defaults, "vertical_m") ?: 0.0
        val defRadius = d(defaults, "radius_m") ?: 10.0

        val waypoints = geo.mapIndexed { idx, (lat, lon) ->
            val w = wpAttrs.getOrNull(idx)
            PlanWaypoint(
                id = w?.get("id") ?: "",
                lat = lat, lon = lon,
                verticalM = w?.let { d(it, "vertical_m") } ?: defVert,
                speedMps = w?.let { d(it, "speed_mps") } ?: defSpeed,
                radiusM = w?.let { d(it, "radius_m") } ?: defRadius,
                behavior = w?.get("behavior")?.let { Plan.normEnum(it) } ?: "TRANSIT",
                loiterS = w?.let { l(it, "loiter_s") } ?: 0L,
            )
        }

        return NormalizedPlan(
            vehicleId = mission["vehicle_id"] ?: "",
            missionType = Plan.normEnum(mission["mission_type"] ?: "CUSTOM"),
            verticalRef = mission["vertical_ref"] ?: "DEPTH_DOWN",
            waypoints = waypoints,
            maxVerticalM = d(constraints, "max_vertical_m") ?: 0.0,
            minVerticalM = d(constraints, "min_vertical_m") ?: 0.0,
            maxSpeedMps = d(constraints, "max_speed_mps") ?: 0.0,
            maxDurationS = l(constraints, "max_duration_s") ?: 0L,
            maxCommsBlackoutS = l(constraints, "max_comms_blackout_s") ?: 0L,
            minBatteryRtbPct = l(constraints, "min_battery_rtb_pct") ?: 0L,
            minBatteryAbortPct = l(constraints, "min_battery_abort_pct") ?: 0L,
            onCommsLoss = contingency["on_comms_loss"]?.let { Plan.normEnum(it) } ?: "",
            onLowBattery = contingency["on_low_battery"]?.let { Plan.normEnum(it) } ?: "",
        )
    }
}
