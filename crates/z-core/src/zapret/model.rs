//! Сериализуемое описание разобранной BAT-стратегии.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Strategy {
    pub name: String,
    pub file_name: String,
    #[serde(default)]
    pub engine: Engine,
    pub raw_args: String,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum Engine {
    #[default]
    Winws,
    Winws2,
}

impl Engine {
    pub fn executable(self) -> &'static str {
        match self {
            Self::Winws => "winws.exe",
            Self::Winws2 => "winws2.exe",
        }
    }
}
