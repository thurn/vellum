//! Optional evidence of the commits a successful push added to master.

use serde::{Deserialize, Serialize};

use super::hub::TipVerified;
use crate::ids::Commit;
use crate::tipround::shared::train::Mutation;

/// The fields of the original verdict stay at the top level for older hubs.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct VerifiedPrefix {
    #[serde(flatten)]
    pub verified: TipVerified,
    /// The journaled promotion binds the exact train pin and lease to the
    /// expected old master and the commit observed on the remote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub train: Option<Mutation>,
    /// A hub receipt scoped to this exact push, issued just before the writer moved master.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiver_confirmation: Option<i64>,
    /// Older verifiers sent only the tip. Its timestamp cannot tell us which landings
    /// actually reached master, so leave the membership unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub promoted: Option<Vec<PromotedCommit>>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PromotedCommit {
    pub commit: Commit,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product: Option<bool>,
}
