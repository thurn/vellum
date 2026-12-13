//! A daemon registry of running activities.
use super::{
    Activity, Arc, AtomicU64, BTreeMap, Clock, Handle, Kind, Mutex, Ordering, Path, Steps,
    StopKeeper, Timestamp, TreeId, Weak, Work, lock,
};

impl Steps {
    pub fn new(clock: Arc<dyn Clock>) -> Steps {
        Steps {
            clock,
            live: Mutex::new(BTreeMap::new()),
            next: AtomicU64::new(1),
            disk_probe: std::sync::OnceLock::new(),
        }
    }

    /// Measures free space on the cloud checkout's volume at verb progress points.
    pub(crate) fn measure_disk(&self, probe: impl Fn() -> Option<u64> + Send + Sync + 'static) {
        let _ = self.disk_probe.set(Arc::new(probe));
    }

    /// A new activity, listed until it finishes or is dropped.
    pub fn begin(&self, kind: Kind, work: Work) -> Arc<Activity> {
        self.begin_adopted(kind, work, None)
    }

    /// Like [`Steps::begin`] for work an earlier daemon started at `started`, if known.
    pub fn begin_adopted(
        &self,
        kind: Kind,
        work: Work,
        started: Option<Timestamp>,
    ) -> Arc<Activity> {
        let disk_probe = match &kind {
            Kind::Verb(verb) if matches!(verb.as_str(), "check" | "land") => {
                self.disk_probe.get().cloned()
            }
            _ => None,
        };
        let activity = Arc::new(Activity::new(
            kind,
            work,
            self.clock.clone(),
            started,
            disk_probe,
        ));
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let mut live = lock(&self.live);
        live.retain(|_, weak| weak.upgrade().is_some_and(|a| !a.is_finished()));
        live.insert(id, Arc::downgrade(&activity));
        activity
    }

    /// The activities that have not finished, oldest first.
    pub fn live(&self) -> Vec<Arc<Activity>> {
        lock(&self.live)
            .values()
            .filter_map(Weak::upgrade)
            .filter(|activity| !activity.is_finished())
            .collect()
    }

    /// Whether any running work is in a part that may not be cut short (see [`critical`]).
    pub fn critical_now(&self) -> bool {
        self.live().iter().any(|activity| activity.in_critical())
    }

    /// The running activity whose reply goes to `handle`.
    pub fn by_handle(&self, handle: &Handle) -> Option<Arc<Activity>> {
        self.live()
            .into_iter()
            .find(|activity| activity.handle().as_ref() == Some(handle))
    }

    /// The activities running in `tree`, whose directory is `path`.
    pub fn in_tree(&self, tree: &TreeId, path: &Path) -> Vec<Arc<Activity>> {
        self.live()
            .into_iter()
            .filter(|activity| {
                let work = activity.work();
                work.tree.as_ref() == Some(tree)
                    && work.tree_path.as_deref().is_none_or(|p| p == path)
            })
            .collect()
    }
}
