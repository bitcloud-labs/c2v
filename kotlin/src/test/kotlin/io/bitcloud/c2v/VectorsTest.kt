package io.bitcloud.c2v

import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

/**
 * Kotlin half of the §8.6.1 bit-identical requirement: this module must reproduce
 * the same committed golden vectors the Rust crate does.
 */
class VectorsTest {
    private fun vectorsDir(): File {
        for (c in listOf("../vectors", "vectors", "../../vectors")) {
            val f = File(c)
            if (f.isDirectory) return f
        }
        error("vectors dir not found from ${File(".").absolutePath}")
    }
    private fun read(p: String): String = File(vectorsDir(), p).readText()

    @Test fun ccp1TransitEncodeByteExact() {
        val expected = read("cot-ccp1/transit-01/expected.cot.xml")
        val got = Encode.encodeMissionCcp1(Fixtures.fixtureTransit())
        assertEquals(expected, got, "CCP-1 transit encode must match the vector byte-for-byte")
        val expectedSha = read("cot-ccp1/transit-01/expected.content_sha256")
        assertEquals(expectedSha, Ids.contentSha256Hex(got.toByteArray(Charsets.UTF_8)) + "\n")
    }

    @Test fun ccp1CommandEncodeByteExact() {
        val expected = read("cot-ccp1/command-abort-01/expected.cot.xml")
        val got = Encode.encodeCommandCcp1(Fixtures.fixtureAbortCommand())
        assertEquals(expected, got)
    }

    @Test fun payloadParityJsonEqualsCot() {
        val expectedPlan = read("payload-parity/v1/transit-01/expected.plan.txt")
        val missionJson = read("payload-parity/v1/transit-01/mission.json")
        val missionCot = read("payload-parity/v1/transit-01/mission.cot.xml")
        val planJson = LaprisJson.decode(missionJson).canonical()
        val planCot = Decode.decodeMissionCcp1(missionCot.toByteArray(Charsets.UTF_8)).canonical()
        assertEquals(planJson, planCot, "JSON and CoT twins must decode to one plan")
        assertEquals(expectedPlan, planJson, "plan drifted from committed vector")
    }

    @Test fun taskingKeyVectorsMatch() {
        val cases = listOf(
            "case01-base", "case02-resend-bumped-time", "case03-remarks-rename",
            "case04-attr-order-entities", "case05-wp-uid-regen", "case06-edit-move",
            "case07-reorder", "case08-invalid-lat",
        )
        var base: String? = null
        for (case in cases) {
            val input = read("tak-tasking-key/v2/$case/input.cot.xml").toByteArray(Charsets.UTF_8)
            val expected = read("tak-tasking-key/v2/$case/expected.json")
            try {
                val k = Ctp.keyForCot(input)
                assertTrue(expected.contains("\"payload_sha256\": \"${k.payloadSha256}\""),
                    "$case: payload_sha256 ${k.payloadSha256} not in expected")
                assertTrue(expected.contains("\"tasking_key\": \"${k.taskingKey}\""),
                    "$case: tasking_key ${k.taskingKey} not in expected")
                if (case == "case01-base") base = k.taskingKey
            } catch (e: CotException) {
                assertTrue(expected.contains("\"invalid\": true"), "$case: expected invalid, got ${e.message}")
            }
        }
        // resend == base, edits supersede
        val b = base!!
        for (same in listOf("case02-resend-bumped-time", "case03-remarks-rename", "case04-attr-order-entities", "case05-wp-uid-regen")) {
            val k = Ctp.keyForCot(read("tak-tasking-key/v2/$same/input.cot.xml").toByteArray(Charsets.UTF_8))
            assertEquals(b, k.taskingKey, "$same must be same key")
        }
        for (sup in listOf("case06-edit-move", "case07-reorder")) {
            val k = Ctp.keyForCot(read("tak-tasking-key/v2/$sup/input.cot.xml").toByteArray(Charsets.UTF_8))
            assertTrue(b != k.taskingKey, "$sup must supersede")
        }
    }
}
