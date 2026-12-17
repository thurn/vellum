//! The result keys and cached results of [`super::CacheGate`].

use std::path::Path;

use ignite_core::ids::{CheckName, InputHash, RecordId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{NewResult, ResultKey};

use super::hex;
use crate::server::Context;

/// The key of `name`, which reads `paths`, in the tree at `path`.
pub fn key(ctx: &Context, path: &Path, name: &str, paths: &[&str]) -> ResultKey {
    let paths: Vec<String> = paths.iter().map(|p| (*p).to_owned()).collect();
    let ids = ctx.git.object_ids(path, &paths).unwrap();
    ResultKey {
        check: CheckName::new(name).unwrap(),
        hash: InputHash::new(format!("{}{}", hex(&format!("{ids:?}")), "0".repeat(24))).unwrap(),
        platform: None,
    }
}

/// Stores `outcome` for `key` in the hub's result cache.
pub fn store(ctx: &Context, key: &ResultKey, outcome: Outcome) {
    let new = NewResult {
        key: key.clone(),
        outcome,
        machine: ctx.machine.clone(),
        record: RecordId(0),
        output: None,
        tail: None,
        cost: ignite_core::protocol::hub::ResultCost::default(),
        areas: Vec::new(),
        stage: None,
    };
    ctx.hub.store(&[new]).unwrap();
}
