use serde::{Deserialize, Serialize};

use crate::messages::{MMetadata, MPlayer};

#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "body")]
pub enum Body {
    MPlayer(MPlayer),
    MMetadata(MMetadata),
}

#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Packet {
    pub id: String,
    #[serde(flatten)]
    pub body: Body,
}

impl Packet {
    pub fn new(id: String, body: Body) -> Self {
        Self { id, body }
    }
}
