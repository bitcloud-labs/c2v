//! CommandKind vocabulary (spec §4.3). draft.5 item 10: PAUSE and HOLD are two
//! distinct wire values that are SEMANTIC ALIASES for one vehicle-defined hold.
//! Both must be accepted and advertised; a vehicle may map both to its Pause.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandKind {
    Pause,
    Hold,
    Resume,
    AbortMission,
    ReturnToBase,
    StartMission,
    SelectMission,
    SkipToItem,
    SetSpeed,
    SetVertical,
    GotoPoint,
    Emergency,
    RequestStatus,
    SetTakDirectTasking,
}

impl CommandKind {
    pub fn wire(&self) -> &'static str {
        match self {
            CommandKind::Pause => "PAUSE",
            CommandKind::Hold => "HOLD",
            CommandKind::Resume => "RESUME",
            CommandKind::AbortMission => "ABORT_MISSION",
            CommandKind::ReturnToBase => "RETURN_TO_BASE",
            CommandKind::StartMission => "START_MISSION",
            CommandKind::SelectMission => "SELECT_MISSION",
            CommandKind::SkipToItem => "SKIP_TO_ITEM",
            CommandKind::SetSpeed => "SET_SPEED",
            CommandKind::SetVertical => "SET_VERTICAL",
            CommandKind::GotoPoint => "GOTO_POINT",
            CommandKind::Emergency => "EMERGENCY",
            CommandKind::RequestStatus => "REQUEST_STATUS",
            CommandKind::SetTakDirectTasking => "SET_TAK_DIRECT_TASKING",
        }
    }

    pub fn from_wire(s: &str) -> Option<CommandKind> {
        Some(match s {
            "PAUSE" => CommandKind::Pause,
            "HOLD" => CommandKind::Hold,
            "RESUME" => CommandKind::Resume,
            "ABORT_MISSION" => CommandKind::AbortMission,
            "RETURN_TO_BASE" => CommandKind::ReturnToBase,
            "START_MISSION" => CommandKind::StartMission,
            "SELECT_MISSION" => CommandKind::SelectMission,
            "SKIP_TO_ITEM" => CommandKind::SkipToItem,
            "SET_SPEED" => CommandKind::SetSpeed,
            "SET_VERTICAL" => CommandKind::SetVertical,
            "GOTO_POINT" => CommandKind::GotoPoint,
            "EMERGENCY" => CommandKind::Emergency,
            "REQUEST_STATUS" => CommandKind::RequestStatus,
            "SET_TAK_DIRECT_TASKING" => CommandKind::SetTakDirectTasking,
            _ => return None,
        })
    }

    /// Whether this kind is eligible for the TAK safety fast path (spec §10.8;
    /// draft.5 item 4: EMERGENCY is never on the fast path).
    pub fn fast_path_eligible(&self) -> bool {
        matches!(self, CommandKind::Pause | CommandKind::Hold | CommandKind::AbortMission)
    }
}
