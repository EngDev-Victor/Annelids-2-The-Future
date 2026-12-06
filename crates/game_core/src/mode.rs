use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameMode {
    Deathmatch,
    TeamDeathmatch,
    CaptureTheFlag,
    Conquest,
    EggHunt,
    KingOfTheHill,
    Mission,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayMode {
    /// Fully offline single player or bot match.
    Offline,
    /// Local multiplayer on same device (hotseat) or same LAN.
    Local,
    /// Online multiplayer (future).
    Online,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchConfig {
    pub mode: GameMode,
    pub play_mode: PlayMode,
    pub turn_time_sec: f32,
    pub max_worms_per_team: u8,
    pub score_limit: u32,
}

impl Default for MatchConfig {
    fn default() -> Self {
        Self {
            mode: GameMode::Deathmatch,
            play_mode: PlayMode::Offline,
            turn_time_sec: 45.0,
            max_worms_per_team: 4,
            score_limit: 10,
        }
    }
}
