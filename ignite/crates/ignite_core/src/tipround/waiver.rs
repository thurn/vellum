//! An operator can acknowledge missing evidence for one offline host and one family.
use crate::protocol::hub::ResultKey;
use crate::{config::Os, time::Timestamp};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformWaiver {
    pub id: i64,
    pub platform: Os,
    pub scope: String,
    pub host: String,
    pub scheduled: bool,
    pub expires_at: Timestamp,
    pub missing_proof: String,
    pub actor: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub platform: Os,
    pub scope: String,
    pub clear: bool,
    pub hours: Option<u16>,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Missing {
    pub grant: i64,
    pub platform: Os,
    pub family: String,
    /// None means the host never supplied a listing.
    pub key: Option<ResultKey>,
}
