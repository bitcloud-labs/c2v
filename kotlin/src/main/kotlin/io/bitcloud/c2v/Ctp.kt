package io.bitcloud.c2v

import org.w3c.dom.Element

data class CotLink(val linkType: String, val point: String, val callsign: String)

data class CotEvent(
    val cotType: String,
    val uid: String,
    val pointLat: String?,
    val pointLon: String?,
    val pointHae: String?,
    val links: List<CotLink>,
    val linkAttr: Map<String, String>,
    val taskAttrs: Map<String, String>,
    val hasTask: Boolean,
)

class KeyResult(val ctp1: String, val payloadSha256: String, val taskingKey: String)

/** CTP-1 canonical payload + tasking key v2 (spec §3.2). Mirrors Rust `cot::ctp`/`key`. */
object Ctp {
    fun parseEvent(xml: ByteArray): CotEvent {
        val doc = Cot.parse(xml)
        val root = doc.documentElement ?: throw CotException("missing event")
        if (Cot.localName(root) != "event") throw CotException("missing event")
        val cotType = root.getAttribute("type")
        val uid = root.getAttribute("uid")
        var pLat: String? = null; var pLon: String? = null; var pHae: String? = null
        Cot.elements(root, "point").firstOrNull()?.let {
            pLat = it.getAttribute("lat"); pLon = it.getAttribute("lon"); pHae = it.getAttribute("hae")
        }
        val links = ArrayList<CotLink>()
        val linkAttr = LinkedHashMap<String, String>()
        val taskAttrs = LinkedHashMap<String, String>()
        var hasTask = false
        // links and link_attr live under detail; task under detail/__c2v
        for (link in Cot.descendants(doc, "link")) {
            links.add(CotLink(link.getAttribute("type"), link.getAttribute("point"), link.getAttribute("callsign")))
        }
        Cot.descendants(doc, "link_attr").firstOrNull()?.let { la ->
            val attrs = la.attributes
            for (i in 0 until attrs.length) {
                val a = attrs.item(i)
                linkAttr[a.nodeName] = a.nodeValue
            }
        }
        Cot.descendants(doc, "task").firstOrNull()?.let { t ->
            hasTask = true
            val attrs = t.attributes
            for (i in 0 until attrs.length) {
                val a = attrs.item(i)
                taskAttrs[a.nodeName] = a.nodeValue
            }
        }
        return CotEvent(cotType, uid, pLat, pLon, pHae, links, linkAttr, taskAttrs, hasTask)
    }

    private fun isRoute(t: String) = t == "b-m-r"
    private fun isPointTasking(t: String) = t.startsWith("b-m-p") || t.startsWith("t-")

    private fun fmtPoint(raw: String): Triple<String, String, String> {
        val parts = raw.split(",")
        if (parts.size < 2) throw CotException("invalid_coord")
        val lat = parts[0].trim().toDoubleOrNull() ?: throw CotException("invalid_coord")
        val lon = parts[1].trim().toDoubleOrNull() ?: throw CotException("invalid_coord")
        if (!lat.isFinite() || !lon.isFinite() || lat < -90.0 || lat > 90.0 || lon < -180.0 || lon > 180.0)
            throw CotException("invalid_coord")
        val hae = parts.getOrNull(2)?.trim()?.toDoubleOrNull()
        return Triple(Fmt.fmtFixed(lat, 7), Fmt.fmtFixed(lon, 7), Fmt.fmtHae(hae))
    }

    fun ctp1Canonical(ev: CotEvent): String {
        val lines = ArrayList<String>()
        lines.add("ctp=1")
        lines.add("type=${Fmt.normCtpValue(ev.cotType)}")
        if (isPointTasking(ev.cotType) && !isRoute(ev.cotType)) {
            val lat = ev.pointLat ?: throw CotException("invalid_coord")
            val lon = ev.pointLon ?: throw CotException("invalid_coord")
            val (la, lo, ha) = fmtPoint("$lat,$lon,${ev.pointHae ?: ""}")
            lines.add("pt=$la,$lo,$ha")
        }
        if (isRoute(ev.cotType)) {
            var i = 0
            for (link in ev.links) {
                if (link.linkType == "b-m-p-w" || link.linkType == "b-m-p-c") {
                    val (la, lo, ha) = fmtPoint(link.point)
                    lines.add("wp=$i|${Fmt.normCtpValue(link.linkType)}|$la,$lo,$ha|${Fmt.normCtpValue(link.callsign)}")
                    i++
                }
            }
            val allowed = setOf("method", "direction", "routetype", "order")
            ev.linkAttr.entries.filter { it.key in allowed }
                .sortedWith(compareBy(byteComparator()) { it.key })
                .forEach { lines.add("ra.${it.key}=${Fmt.normCtpValue(it.value)}") }
        }
        if (ev.hasTask) {
            ev.taskAttrs.entries
                .sortedWith(compareBy(byteComparator()) { it.key })
                .forEach { lines.add("task.${it.key}=${Fmt.normCtpValue(it.value)}") }
        }
        val sb = StringBuilder()
        for (l in lines) { sb.append(l); sb.append('\n') }
        return sb.toString()
    }

    /** Sort by raw UTF-8 bytes, not locale collation (spec §8.6). */
    private fun byteComparator(): Comparator<String> = Comparator { a, b ->
        val ba = a.toByteArray(Charsets.UTF_8); val bb = b.toByteArray(Charsets.UTF_8)
        val n = minOf(ba.size, bb.size)
        for (i in 0 until n) {
            val x = ba[i].toInt() and 0xff; val y = bb[i].toInt() and 0xff
            if (x != y) return@Comparator x - y
        }
        ba.size - bb.size
    }

    fun payloadSha256Hex(ctp1: String): String = Ids.hexLower(Ids.sha256(ctp1.toByteArray(Charsets.UTF_8)))

    fun taskingKey(uid: String, payloadHex: String): String {
        val md = java.security.MessageDigest.getInstance("SHA-256")
        md.update("c2v-tak-key-v2".toByteArray(Charsets.UTF_8))
        md.update(0x0A)
        md.update(uid.toByteArray(Charsets.UTF_8))
        md.update(0x0A)
        md.update(payloadHex.toByteArray(Charsets.UTF_8))
        val digest = md.digest()
        return Ids.hexLower(digest.copyOfRange(0, 16))
    }

    fun keyForEvent(ev: CotEvent): KeyResult {
        val ctp1 = ctp1Canonical(ev)
        val payload = payloadSha256Hex(ctp1)
        return KeyResult(ctp1, payload, taskingKey(ev.uid, payload))
    }

    fun keyForCot(xml: ByteArray): KeyResult = keyForEvent(parseEvent(xml))
}
