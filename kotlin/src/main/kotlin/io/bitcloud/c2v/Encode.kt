package io.bitcloud.c2v

/** CCP-1 byte-stable encoders (spec §6.3, §6.4). Mirrors Rust `cot::encode`. */
object Encode {
    private const val HAE_UNKNOWN = "9999999.0"
    private const val XLESS = "9999999.0"

    private fun esc(s: String): String {
        val sb = StringBuilder(s.length)
        for (ch in s) when (ch) {
            '&' -> sb.append("&amp;")
            '<' -> sb.append("&lt;")
            '>' -> sb.append("&gt;")
            '"' -> sb.append("&quot;")
            else -> sb.append(ch)
        }
        return sb.toString()
    }

    private fun lat7(v: Double) = Fmt.fmtFixed(v, 7)

    fun encodeMissionCcp1(m: MissionDoc): String {
        val s = StringBuilder()
        s.append("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n")
        s.append("<event version=\"2.0\" uid=\"${esc(m.uid)}\" type=\"b-m-r\" how=\"h-g-i-g-o\" time=\"${esc(m.time)}\" start=\"${esc(m.start)}\" stale=\"${esc(m.stale)}\">\n")
        val pLat: String; val pLon: String
        if (m.waypoints.isNotEmpty()) {
            pLat = lat7(m.waypoints[0].position.latDeg); pLon = lat7(m.waypoints[0].position.lonDeg)
        } else { pLat = "0.0000000"; pLon = "0.0000000" }
        s.append("  <point lat=\"$pLat\" lon=\"$pLon\" hae=\"$HAE_UNKNOWN\" ce=\"$XLESS\" le=\"$XLESS\"/>\n")
        s.append("  <detail>\n")
        s.append("    <contact callsign=\"${esc(m.missionName)}\"/>\n")
        m.waypoints.forEachIndexed { i, wp ->
            val hae = when (m.verticalRef) {
                VerticalRef.ALTITUDE_HAE -> wp.position.verticalM?.let { Fmt.fmtFixed(it, 1) } ?: HAE_UNKNOWN
                else -> HAE_UNKNOWN
            }
            s.append("    <link uid=\"${esc(m.uid)}.wp.$i\" type=\"${esc(wp.cotLinkType)}\" point=\"${lat7(wp.position.latDeg)},${lat7(wp.position.lonDeg)},$hae\" callsign=\"${esc(wp.id)}\" relation=\"c\"/>\n")
        }
        val ra = m.routeAttrs
        if (ra.method != null || ra.direction != null || ra.routetype != null || ra.order != null) {
            val sb = StringBuilder()
            ra.method?.let { sb.append(" method=\"${esc(it)}\"") }
            ra.direction?.let { sb.append(" direction=\"${esc(it)}\"") }
            ra.routetype?.let { sb.append(" routetype=\"${esc(it)}\"") }
            ra.order?.let { sb.append(" order=\"${esc(it)}\"") }
            s.append("    <link_attr$sb/>\n")
        }
        s.append("    <__c2v v=\"1.0\" profile=\"c2v_cot_1\">\n")
        s.append("      <mission mission_id=\"${esc(m.missionId)}\" vehicle_id=\"${esc(m.vehicleId)}\" mission_type=\"${esc(m.missionType)}\" vertical_ref=\"${m.verticalRef.wire}\" units=\"si\"/>\n")
        s.append("      <defaults speed_mps=\"${Fmt.fmtFixed(m.defaults.speedMps,3)}\" vertical_m=\"${Fmt.fmtFixed(m.defaults.verticalM,2)}\" radius_m=\"${Fmt.fmtFixed(m.defaults.radiusM,2)}\"/>\n")
        m.waypoints.forEachIndexed { i, wp ->
            val sb = StringBuilder(" i=\"$i\" id=\"${esc(wp.id)}\" behavior=\"${esc(wp.behavior)}\"")
            wp.speedMps?.let { sb.append(" speed_mps=\"${Fmt.fmtFixed(it,3)}\"") }
            wp.position.verticalM?.let { sb.append(" vertical_m=\"${Fmt.fmtFixed(it,2)}\"") }
            wp.radiusM?.let { sb.append(" radius_m=\"${Fmt.fmtFixed(it,2)}\"") }
            wp.loiterS?.let { sb.append(" loiter_s=\"$it\"") }
            s.append("      <wp$sb/>\n")
        }
        val c = m.constraints
        s.append("      <constraints max_vertical_m=\"${Fmt.fmtFixed(c.maxVerticalM,2)}\" min_vertical_m=\"${Fmt.fmtFixed(c.minVerticalM,2)}\" max_speed_mps=\"${Fmt.fmtFixed(c.maxSpeedMps,3)}\" max_duration_s=\"${c.maxDurationS}\" max_comms_blackout_s=\"${c.maxCommsBlackoutS}\" min_battery_rtb_pct=\"${c.minBatteryRtbPct}\" min_battery_abort_pct=\"${c.minBatteryAbortPct}\"/>\n")
        for (z in m.zoneRefs) s.append("      <zone_ref kind=\"${esc(z.kind)}\" id=\"${esc(z.id)}\"/>\n")
        for (k in m.keepouts) {
            val sb = StringBuilder(" id=\"${esc(k.id)}\" kind=\"${esc(k.kind)}\" category=\"${esc(k.category)}\" lat=\"${lat7(k.lat)}\" lon=\"${lat7(k.lon)}\" radius_m=\"${Fmt.fmtFixed(k.radiusM,2)}\"")
            k.positionSigmaM?.let { sb.append(" position_sigma_m=\"${Fmt.fmtFixed(it,2)}\"") }
            sb.append(" version=\"${esc(k.version)}\"")
            s.append("      <keepout$sb/>\n")
        }
        m.contingency?.let { ct ->
            s.append("      <contingency on_comms_loss=\"${esc(ct.onCommsLoss)}\" on_low_battery=\"${esc(ct.onLowBattery)}\" on_geofence_breach=\"${esc(ct.onGeofenceBreach)}\" on_sensor_fault=\"${esc(ct.onSensorFault)}\" on_nav_degraded=\"${esc(ct.onNavDegraded)}\" max_comms_blackout_s=\"${ct.maxCommsBlackoutS}\" rtb_battery_pct=\"${ct.rtbBatteryPct}\" abort_battery_pct=\"${ct.abortBatteryPct}\">\n")
            ct.rally?.let { r -> s.append("        <rally lat=\"${lat7(r.latDeg)}\" lon=\"${lat7(r.lonDeg)}\" vertical_m=\"${Fmt.fmtFixed(r.verticalM ?: 0.0,2)}\"/>\n") }
            ct.recovery?.let { r -> s.append("        <recovery lat=\"${lat7(r.latDeg)}\" lon=\"${lat7(r.lonDeg)}\" vertical_m=\"${Fmt.fmtFixed(r.verticalM ?: 0.0,2)}\"/>\n") }
            s.append("      </contingency>\n")
        }
        s.append("    </__c2v>\n")
        s.append("  </detail>\n")
        s.append("</event>\n")
        return s.toString()
    }

    fun encodeCommandCcp1(cmd: CommandDoc): String {
        val s = StringBuilder()
        s.append("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n")
        s.append("<event version=\"2.0\" uid=\"${esc(cmd.uid)}\" type=\"t-x-c2v-task\" how=\"h-g-i-g-o\" time=\"${esc(cmd.time)}\" start=\"${esc(cmd.start)}\" stale=\"${esc(cmd.stale)}\">\n")
        s.append("  <point lat=\"0.0000000\" lon=\"0.0000000\" hae=\"$HAE_UNKNOWN\" ce=\"$XLESS\" le=\"$XLESS\"/>\n")
        s.append("  <detail>\n")
        s.append("    <__c2v v=\"1.0\" profile=\"c2v_cot_1\">\n")
        val sb = StringBuilder(" command=\"${esc(cmd.kind)}\" target=\"${esc(cmd.target)}\" command_id=\"${esc(cmd.commandId)}\"")
        cmd.missionId?.let { sb.append(" mission_id=\"${esc(it)}\"") }
        for ((k, v) in cmd.params.toSortedMap()) sb.append(" $k=\"${esc(v)}\"")
        sb.append(" priority=\"${esc(cmd.priority)}\"")
        s.append("      <task$sb/>\n")
        s.append("    </__c2v>\n")
        s.append("  </detail>\n")
        s.append("</event>\n")
        return s.toString()
    }
}
