use serde::{Deserialize, Serialize};

pub const PROTO_VER: u32 = 1;

#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Button {
    Prev,
    Play,
    Next,
}

#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MPlayer {
    pub button: Button,
}

#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MMetadata {
    pub artwork_path: Option<String>,
    pub song_name: Option<String>,
    pub artist: Option<Vec<String>>,
    pub album: Option<String>,
}
