use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProblemProgress {
    pub problem_id: u32,
    pub solved_on: Option<String>,
    pub revised_on: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LeetcodeState {
    pub target_rating: u32,
    pub progress: Vec<ProblemProgress>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProgressUpdate {
    pub solved_on: Option<String>,
    pub revised_on: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettingsUpdate {
    pub target_rating: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RewardLedgerEntry {
    pub id: String,
    pub minutes: u32,
    pub kind: String,
    pub reason: String,
    pub created_at: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RewireState {
    pub balance: i64,
    pub entries: Vec<RewardLedgerEntry>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RewardChange {
    pub minutes: u32,
    pub reason: Option<String>,
    #[serde(default)]
    pub session_id: Option<String>,
}
