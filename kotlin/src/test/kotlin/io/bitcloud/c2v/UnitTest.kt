package io.bitcloud.c2v

import kotlin.test.Test
import kotlin.test.assertEquals

class UnitTest {
    @Test fun fixedPointRoundHalfEven() {
        assertEquals("0.772", Fmt.fmtFixed(0.771666, 3))
        assertEquals("2.572", Fmt.fmtFixed(2.5722200, 3))
        assertEquals("0.0000000", Fmt.fmtFixed(-0.0, 7))
        assertEquals("37.7749000", Fmt.fmtFixed(37.7749, 7))
        assertEquals("-122.4194000", Fmt.fmtFixed(-122.4194, 7))
        assertEquals("12.00", Fmt.fmtFixed(12.0, 2))
        assertEquals("0.12", Fmt.fmtFixed(0.125, 2))
        assertEquals("0.14", Fmt.fmtFixed(0.135, 2))
    }

    @Test fun haeUnknown() {
        assertEquals("u", Fmt.fmtHae(null))
        assertEquals("u", Fmt.fmtHae(9_999_999.0))
        assertEquals("u", Fmt.fmtHae(Double.NaN))
        assertEquals("12.3", Fmt.fmtHae(12.34))
    }

    @Test fun ctpEscaping() {
        assertEquals("a\\|b\\=c\\\\d", Fmt.normCtpValue("a|b=c\\d"))
        assertEquals("two spaces", Fmt.normCtpValue("  two   spaces  "))
    }

    @Test fun idScheme() {
        assertEquals("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            Ids.contentSha256Hex(ByteArray(0)))
    }
}
