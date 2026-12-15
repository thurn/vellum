use super::{
    Arc, Base, Context, CoreLender, IdleHost, LandTrees, Launcher, LiveHost, LongVerb,
    MachineTrees, Result, TreeConfig, Trees, checking_with, long_verbs,
};
use crate::tip::{CheckTipWork, TipRoundVerb};
use ignite_core::traits::Builds;

/// What a verb process runs its verb with (see `crate::verbproc`): the context, with `launcher`
/// and `builds` asking the daemon, and the long verbs, built over the machine's trees as the
/// daemon builds them, with landing trees as `landing` makes them from the machine's. The
/// internal verbs the daemon's loops start come last, such as a round of tip verification (see
/// `crate::tip::TipLoop`). Nothing here changes the trees or starts a loop: that stays the
/// daemon's.
pub fn verb_side(
    base: &Base,
    launcher: Arc<dyn Launcher>,
    builds: Arc<dyn Builds>,
    landing: impl FnOnce(MachineTrees) -> Arc<dyn LandTrees>,
    lender: Arc<dyn CoreLender>,
    idle_host: impl FnOnce(LiveHost) -> Box<dyn IdleHost>,
) -> Result<(Context, Vec<LongVerb>)> {
    let repo = &base.options.repo;
    let tree_config = TreeConfig::new(repo, &base.config, &base.derived, &base.manifest);
    let trees = Trees::new(
        tree_config,
        base.open()?,
        base.clock.clone(),
        builds.clone(),
    )
    .with_tree_records(base.machine.clone(), base.options.version.clone(), None);
    let landing_trees = landing(MachineTrees {
        trees: trees.clone(),
    });
    let (checks, landing, idle) =
        checking_with(base, landing_trees.clone(), &trees, lender, idle_host)?;
    let ctx = Context {
        config: base.config.clone(),
        repo: repo.clone(),
        machine: base.machine.clone(),
        clock: base.clock.clone(),
        hub: base.hub.clone(),
        git: base.git.clone(),
        launcher,
        builds,
        session: None,
        tree: None,
    };
    let mut verbs = long_verbs(&checks, &landing, &idle);
    verbs.push((
        Box::new(crate::land::attribution::AttributionVerb {
            landing,
            landing_trees: trees.landing_count(),
        }),
        false,
    ));
    verbs.push((
        Box::new(crate::main::NativeSweep {
            checks: checks.clone(),
            trees: landing_trees.clone(),
        }),
        false,
    ));
    let tip_work = CheckTipWork {
        checks: checks.clone(),
        trees: landing_trees,
        landing_trees: trees.landing_count(),
        tree_wait: crate::tip::TreeWait::default(),
        round_tree: crate::tip::RoundTree::default(),
    };
    let round = TipRoundVerb::new(
        Arc::new(tip_work),
        base.options.version.clone(),
        base.options.hostname.clone(),
        Some(base.home("daemon.db")),
    )
    .with_native_clocks();
    verbs.push((Box::new(round), false));
    Ok((ctx, verbs))
}
