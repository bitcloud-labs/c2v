package io.bitcloud.c2v

/**
 * Canonical domain fixtures, byte-identical to the Rust `fixtures` module, used to
 * VERIFY the golden vectors. KTS = 0.514444; speeds stored in SI.
 */
object Fixtures {
    private const val KTS = 0.514444

    fun fixtureTransit(): MissionDoc = MissionDoc(
        missionId = "MSN-POSEIDON-FIXTURE",
        uid = "poseidon.sf.plan.MSN-POSEIDON-FIXTURE",
        vehicleId = "lapris-1",
        missionType = "TRANSIT",
        verticalRef = VerticalRef.DEPTH_DOWN,
        missionName = "Transit SF-1",
        defaults = Defaults(1.5 * KTS, 12.0, 8.0),
        waypoints = listOf(
            Waypoint("WP-0", Wgs84(37.7749, -122.4194, 12.0), "b-m-p-w", "TRANSIT", 1.5 * KTS, 8.0, 0),
            Waypoint("WP-1", Wgs84(37.7754, -122.4188, 12.0), "b-m-p-c", "TRANSIT", 1.5 * KTS, 8.0, 30),
        ),
        constraints = Constraints(50.0, 1.0, 5.0 * KTS, 5400, 1200, 25, 10),
        contingency = Contingency(
            "HOLD", "RTB", "SURFACE", "CONTINUE", "SURFACE",
            1200, 25, 10, Wgs84(37.7749, -122.4194, 0.0), null,
        ),
        time = "2026-11-29T05:00:00.000Z",
        start = "2026-11-29T05:00:00.000Z",
        stale = "2026-11-30T05:00:00.000Z",
        routeAttrs = RouteAttrs("Watercraft", "Infil", "Primary", "Ascending Check Points"),
    )

    fun fixtureAbortCommand(): CommandDoc = CommandDoc(
        commandId = "CMD-018f1b2c-0000-7000-8000-0000000000aa",
        uid = "poseidon.sf.cmd.CMD-018f1b2c-0000-7000-8000-0000000000aa",
        kind = "ABORT_MISSION",
        target = "lapris-1",
        missionId = "MSN-POSEIDON-FIXTURE",
        priority = "FLASH",
        time = "2026-11-29T05:10:00.000Z",
        start = "2026-11-29T05:10:00.000Z",
        stale = "2026-11-29T05:15:00.000Z",
        params = mapOf("post_action" to "RTB"),
    )
}
