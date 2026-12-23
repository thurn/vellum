//! What an earlier gate of the same landing, which passed, lets a later pass skip.

use ignite_core::manifest::Family;

use super::super::{Checks, OpenTree};
use crate::server::Context;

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
    /// The files whose patch differs from the version of the change the passing gate judged,
    /// when that version was on another base; `None` when the change is the same. A family whose
    /// inputs these files touch is judged again. Any other family reads the patch that already
    /// passed, so it is carried over whatever landed since, as it is when a landing replays a
    /// passed change onto a newer tip. `moved` sends back only the families a replay runs again,
    /// which are those that build and those of `recheck_on_overlap`, and those that block every
    /// landing whatever it changed, which read the whole repository. A family with an
    /// `always_when` blocks only the landings that change those paths, so the commits landed
    /// since that could alter its answer each passed it themselves.
    ///
    /// Of the 83 times to 2026-12-23 that a machine's landing passed the gate a second time on a
    /// newer base, 59 were for changes to the engine. In 22 of those the engine's part of the
    /// patch was the same, and the conflict was in documentation, tools or the client. Each
    /// built the engine's programs and played its checks again.
    pub repatched: Option<Vec<String>>,
}

impl Carried {
    /// Whether `family`, which the passing gate judged, is judged again when `moved` touches
    /// its inputs.
    pub fn rejudges(&self, family: &str) -> bool {
        self.rejudged
            .as_ref()
            .is_none_or(|only| only.iter().any(|f| f == family))
    }

    /// Whether `family` passed on an earlier version of the change and is carried over to this
    /// one: `repatched` holds the files whose patch differs, `reads` says whether the family can
    /// read any of the paths it is given, and `on_replay` whether what landed since can send it
    /// back (see [`Carried::repatched`]).
    pub fn keeps(
        &self,
        family: &str,
        repatched: &[String],
        on_replay: bool,
        reads: impl Fn(&[String]) -> bool,
    ) -> bool {
        self.families.iter().any(|f| f == family)
            && !reads(repatched)
            && !(on_replay && reads(&self.moved))
    }
}

impl Checks {
    /// Splits the families the change can affect into those to judge again and the names of
    /// those `carried` carries over: a family the earlier gate judged, whose inputs the files
    /// in `carried.moved` touch none of or that `carried` does not judge again whatever moved
    /// (see [`Carried::rejudges`]). A family the earlier gate did not judge, such as one the
    /// commits landed since declared, is always judged.
    pub(super) fn carry<'a>(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: Vec<(&'a str, &'a Family)>,
        carried: &Carried,
    ) -> (Vec<(&'a str, &'a Family)>, Vec<String>) {
        if let Some(repatched) = &carried.repatched {
            let (kept, again): (Vec<_>, Vec<_>) = among.into_iter().partition(|(name, family)| {
                let whole_repository = family.always && family.always_when.is_empty();
                let on_replay = family.builds
                    || whole_repository
                    || ctx
                        .config
                        .land
                        .recheck_on_overlap
                        .iter()
                        .any(|check| check.family() == *name);
                carried.keeps(name, repatched, on_replay, |paths| {
                    self.may_read(ctx, tree, (*name, *family), paths)
                })
            });
            return (
                again,
                kept.iter().map(|(name, _)| (*name).to_owned()).collect(),
            );
        }
        let (judged, new): (Vec<_>, Vec<_>) = among
            .iter()
            .copied()
            .partition(|(name, _)| carried.families.iter().any(|f| f == name));
        let (judged, kept): (Vec<_>, Vec<_>) = judged
            .into_iter()
            .partition(|(name, _)| carried.rejudges(name));
        let (touched, mut untouched) = self.scope(ctx, tree, &judged, &carried.moved);
        untouched.extend(kept.iter().map(|(name, _)| (*name).to_owned()));
        let again = among
            .into_iter()
            .filter(|(name, _)| {
                new.iter().any(|(n, _)| n == name) || touched.iter().any(|(n, _)| n == name)
            })
            .collect();
        (again, untouched)
    }
}
