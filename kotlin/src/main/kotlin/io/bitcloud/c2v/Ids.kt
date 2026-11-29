package io.bitcloud.c2v

import java.security.MessageDigest
import java.util.UUID

/** ID scheme and content hashing (spec §3.1, §6.5). Mirrors the Rust `ids` module. */
object Ids {
    fun newCommandId(): String = "CMD-${uuidV7()}"
    fun newMissionId(): String = "MSN-${uuidV7()}"
    fun takCommandId(key: String): String = "TAK-$key"
    fun takmMissionId(key: String): String = "TAKM-$key"

    fun sha256(bytes: ByteArray): ByteArray =
        MessageDigest.getInstance("SHA-256").digest(bytes)

    fun hexLower(bytes: ByteArray): String {
        val sb = StringBuilder(bytes.size * 2)
        for (b in bytes) sb.append("%02x".format(b.toInt() and 0xff))
        return sb.toString()
    }

    fun contentSha256Hex(bytes: ByteArray): String = hexLower(sha256(bytes))

    /** Minimal time-ordered UUIDv7 (RFC 9562 layout). */
    private fun uuidV7(): String {
        val now = System.currentTimeMillis()
        val rnd = java.util.Random()
        var msb = (now and 0xFFFFFFFFFFFFL) shl 16
        msb = msb or (0x7L shl 12)
        msb = msb or (rnd.nextInt(0x1000).toLong())
        var lsb = rnd.nextLong()
        lsb = (lsb and 0x3FFFFFFFFFFFFFFFL.inv().inv()) // keep bits
        lsb = (lsb and 0x3FFFFFFFFFFFFFFFL) or (0x2L shl 62) // variant 10
        return UUID(msb, lsb).toString()
    }
}
