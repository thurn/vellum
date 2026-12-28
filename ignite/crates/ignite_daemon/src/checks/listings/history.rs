//! Stage-specific adapters may discover extra checks after a nightly
//! failure. Use the same immutable history bytes for lookup and discovery.
use super::{Checks, Context, Family, InputHash, OpenTree, hash};
use crate::checks::verbs;
use ignite_core::{
    ids::CheckName,
    protocol::hub::{CHECK_PAGE_BYTES, RunStage},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock, atomic::Ordering},
};

struct File {
    path: PathBuf,
    bytes: String,
}

impl Drop for File {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

pub(in crate::checks) struct Signals {
    stage: RunStage,
    pub(in crate::checks) required: BTreeSet<CheckName>,
    files: Mutex<BTreeMap<String, Option<File>>>,
    regressions: OnceLock<BTreeSet<CheckName>>,
    pub(in crate::checks) history: Option<Arc<crate::checks::GateHistory>>,
    /// The records of the landing this tree is a pass of, when it is not a gate. It shares
    /// only the discovery signals: no verdict of an earlier pass stands in this tree.
    pub(in crate::checks) discovery: Option<Arc<crate::checks::GateHistory>>,
}

impl Signals {
    pub(in crate::checks) fn new(stage: RunStage) -> Self {
        Self {
            stage,
            required: BTreeSet::new(),
            files: Mutex::default(),
            regressions: OnceLock::new(),
            history: None,
            discovery: None,
        }
    }

    pub(in crate::checks) fn stage(&self) -> RunStage {
        self.stage
    }

    pub(super) fn key(
        &self,
        checks: &Checks,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        base: InputHash,
    ) -> InputHash {
        if !family.stage_history {
            return base;
        }
        let mut files = self
            .files
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let file = files
            .entry(name.into())
            .or_insert_with(|| self.read(checks, ctx, tree, name, &base));
        let content = file.as_ref().map_or("unavailable", |f| f.bytes.as_str());
        hash::listing_key(&base, "stage discovery", content, None, None)
    }

    fn read(
        &self,
        checks: &Checks,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        base: &InputHash,
    ) -> Option<File> {
        let response = match self.history.as_ref().or(self.discovery.as_ref()) {
            Some(history) => history.stage_history(checks.history.as_ref(), name, base),
            None => checks.history.stage_history(name),
        };
        let available = response.is_some();
        let mut history = response.unwrap_or_default();
        if self.stage == RunStage::Gate {
            history.changed_paths.extend(
                verbs::worktree_changes(checks, ctx, tree)
                    .ok()?
                    .paths
                    .iter()
                    .cloned(),
            );
        }
        // The families on this pass share one current answer. The next pass opens its
        // own tree, and a failed request can be retried by the next family on this pass.
        let regressions = self.regressions.get().or_else(|| {
            let open = ctx.hub.open_regressions().ok()?;
            Some(
                self.regressions
                    .get_or_init(|| open.into_iter().map(|r| r.check).collect()),
            )
        });
        history.required.extend(
            self.required
                .iter()
                .chain(regressions.into_iter().flatten())
                .filter(|check| check.family() == name)
                .map(ToString::to_string),
        );
        let mut value = serde_json::to_value(&history).ok()?;
        if !available {
            value.as_object_mut()?.remove("failed_30d");
            value.as_object_mut()?.remove("scores");
        }
        let bytes = serde_json::to_string(&value).ok()?;
        if bytes.len() > CHECK_PAGE_BYTES {
            return None;
        }
        let dir = &checks.settings.outputs;
        fs::create_dir_all(dir).ok()?;
        let path = dir.join(format!(
            "stage-history-{}-{}.json",
            std::process::id(),
            checks.next_file.fetch_add(1, Ordering::Relaxed)
        ));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&path).ok()?;
        let snapshot = File { path, bytes };
        file.write_all(snapshot.bytes.as_bytes()).ok()?;
        Some(snapshot)
    }

    pub(super) fn mark_witnesses(&self, name: &str, listed: &mut [super::Listed]) {
        if self.stage != RunStage::TipBefore {
            return;
        }
        let files = self
            .files
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let signals = files.get(name).and_then(Option::as_ref).and_then(|file| {
            serde_json::from_str::<ignite_core::score::shares::StageHistory>(&file.bytes).ok()
        });
        // Unknown history requires the full conservative inventory. A prior
        // failure belongs to the same check even when the nightly family differs.
        for check in listed {
            let key = check.check.as_str();
            check.candidate_required |= signals.as_ref().is_none_or(|h| {
                h.failed_30d.contains(key)
                    || h.required.contains(key)
                    || key.split_once(':').is_some_and(|(_, suffix)| {
                        h.failed_30d.contains(&format!("{name}-nightly:{suffix}"))
                    })
            });
        }
    }

    pub(in crate::checks) fn path(&self, name: &str) -> Option<String> {
        let files = self
            .files
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        files.get(name)?.as_ref()?.path.to_str().map(String::from)
    }
}
