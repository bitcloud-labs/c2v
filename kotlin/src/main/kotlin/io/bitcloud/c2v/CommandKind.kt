package io.bitcloud.c2v

/**
 * CommandKind vocabulary (spec §4.3). draft.5 item 10: PAUSE and HOLD are two
 * distinct wire values that are SEMANTIC ALIASES for one vehicle-defined hold.
 */
enum class CommandKind(val wire: String, val fastPathEligible: Boolean = false) {
    PAUSE("PAUSE", true),
    HOLD("HOLD", true),
    RESUME("RESUME"),
    ABORT_MISSION("ABORT_MISSION", true),
    RETURN_TO_BASE("RETURN_TO_BASE"),
    START_MISSION("START_MISSION"),
    SELECT_MISSION("SELECT_MISSION"),
    SKIP_TO_ITEM("SKIP_TO_ITEM"),
    SET_SPEED("SET_SPEED"),
    SET_VERTICAL("SET_VERTICAL"),
    GOTO_POINT("GOTO_POINT"),
    EMERGENCY("EMERGENCY"),            // item 4: never fast-path
    REQUEST_STATUS("REQUEST_STATUS"),
    SET_TAK_DIRECT_TASKING("SET_TAK_DIRECT_TASKING");

    companion object {
        fun fromWire(s: String): CommandKind? = entries.firstOrNull { it.wire == s }
    }
}
