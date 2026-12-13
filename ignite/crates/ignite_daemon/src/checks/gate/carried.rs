//! What an earlier gate of the same landing, which passed, lets a later pass skip.

/// What an earlier gate of the same landing, which passed, lets a later pass skip.
///
/// A landing that lost the race for the tip rebases onto the new tip and gates again. The
/// rebased commit differs from the one that passed only in `moved`, the files the commits
/// landed since changed, so a family the change could affect, and whose inputs `moved` touches
/// none of, would read exactly what it read before. Such a family is carried over instead of
/// being listed, hashed and looked up again; when every family is, the gate runs nothing and
/// the landing pushes at once. The landing passes this only when the change's own files are
/// the same as in the pass that passed, because the scope is judged from them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Carried {
    /// The families the passing gate judged: its [`super::GateRun::scoped`].
    pub families: Vec<String>,
    /// The paths that differ between the commit whose gate passed and the commit gated now.
    pub moved: Vec<String>,
    /// When set, the only families that `moved` can send back to be judged again; every other
    /// family the passing gate judged is carried over whatever moved. `None` judges again any
    /// family whose inputs `moved` touches.
    ///
    /// A landing by verdict sets it for a change to Ignite's own source, which is gated on the
    /// exact tip only so that Ignite is compiled and tested on the commit that moves the release
    /// ref (see `land::passes::exact_tip_families`). Its other families answer the same question
    /// a verdict answers for any other change: whether the change passes on the base it was
    /// judged on. On 2026-12-12 a cloud landing of an Ignite change that edited a check manifest
    /// started 14 gate passes in 4 hours without landing: each pass rebuilt the client and
    /// replayed every card moment, about 25 minutes, because about 30 commits an hour touching
    /// the engine and client landed meanwhile, and each such commit had passed its own gate.
    pub rejudged: Option<Vec<String>>,
}

impl Carried {
    /// Whether `family`, which the passing gate judged, is judged again when `moved` touches
    /// its inputs.
    pub fn rejudges(&self, family: &str) -> bool {
        self.rejudged
            .as_ref()
            .is_none_or(|only| only.iter().any(|f| f == family))
    }
}
