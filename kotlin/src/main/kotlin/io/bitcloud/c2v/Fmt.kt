package io.bitcloud.c2v

import java.text.Normalizer

/**
 * Cross-language-stable numeric and string formatting (spec §3.2.1, §6.3).
 * Mirrors the Rust `fmt` module bit-for-bit. Own round-half-to-even fixed-point
 * formatter so JVM Double.toString differences cannot change bytes.
 *
 * NOTE (spec §8.6): this JVM module uses java.text.Normalizer for NFC. The KMP
 * commonMain artifact must instead ship pinned NFC tables; tracked for M0 CI.
 */
object Fmt {
    private fun pow10(n: Int): Double = when (n) {
        0 -> 1.0; 1 -> 10.0; 2 -> 100.0; 3 -> 1000.0
        4 -> 1e4; 5 -> 1e5; 6 -> 1e6; 7 -> 1e7
        else -> throw IllegalArgumentException("unsupported digits $n")
    }

    fun fmtFixed(x: Double, digits: Int): String {
        val scale = pow10(digits)
        val scaled = x * scale
        val neg = (1.0 / scaled) < 0 || scaled < 0.0 // sign incl. -0.0
        val a = Math.abs(scaled)
        val floor = Math.floor(a)
        val frac = a - floor
        val rounded: Double = when {
            frac < 0.5 -> floor
            frac > 0.5 -> floor + 1.0
            else -> if (floor.toLong() % 2L == 0L) floor else floor + 1.0
        }
        val intPart = rounded.toLong()
        val sign = if (neg && intPart != 0L) "-" else ""
        if (digits == 0) return "$sign$intPart"
        val divisor = pow10(digits).toLong()
        val whole = intPart / divisor
        val fracPart = Math.abs(intPart % divisor)
        val fracStr = fracPart.toString().padStart(digits, '0')
        return "$sign$whole.$fracStr"
    }

    fun fmtHae(hae: Double?): String =
        if (hae != null && hae.isFinite() && hae < 9_999_999.0) fmtFixed(hae, 1) else "u"

    fun normCtpValue(s: String): String {
        val nfc = Normalizer.normalize(s, Normalizer.Form.NFC)
        val trimmed = nfc.trim()
        val sb = StringBuilder()
        var inWs = false
        for (ch in trimmed) {
            if (ch.isWhitespace()) {
                if (!inWs) { sb.append(' '); inWs = true }
            } else { sb.append(ch); inWs = false }
        }
        val out = StringBuilder()
        for (ch in sb) {
            when (ch) {
                '\\' -> out.append("\\\\")
                '|' -> out.append("\\|")
                '=' -> out.append("\\=")
                '\n' -> out.append("\\n")
                else -> out.append(ch)
            }
        }
        return out.toString()
    }
}
