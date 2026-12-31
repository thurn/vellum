//! The effects of layer 7c that read the toughness they change
//! ([`static_ability::reads_own_toughness`]): "Y is equal to X or to enchanted creature's toughness
//! minus 1, whichever is smaller".
//!
//! Implements: none. Orders effects by the dependencies that `dependency` declares.
//!
//! Applying any other effect of the layer would change what such an effect does, so it depends on
//! each of them and waits until they have applied (see CR 613.8a and see CR 613.8b). The counters
//! are a part of the layer too (see CR 613.4c). Two such effects on one creature depend on each
//! other, so they apply in timestamp order (see CR 613.8b), each to the toughness that the earlier
//! one left. Only a game with such a card comes here ([`Capability::LayersReadToughness`]).
//!
//! [`Capability::LayersReadToughness`]: crate::table::Capability::LayersReadToughness

use vellum_kernel::effects::LayerChange;
use vellum_kernel::static_ability;

use super::{Apply, Begun, Trace, apply_in_order, apply_one};
use crate::card::Layer;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::table::{Capability, GameTable};
use vellum_kernel::derive::Rederive;

/// Whether `a` is a part of such an effect.
fn waits<L: Layout>(t: &GameTable, a: &Apply<L>) -> bool {
    let LayerChange::Read { face, ability, .. } = a.change else {
        return false;
    };
    a.layer == Layer::PtModifying
        && super::granted::read_by::<L>(t, a.source, face, ability)
            .layer()
            .is_some_and(static_ability::reads_own_toughness)
}

/// Applies `to_7c`, the effects of every layer up to 7c, but for those that wait.
#[cold]
#[inline(never)]
pub(super) fn before_counters<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    to_7c: &[Apply<L>],
    begun: &mut Option<L::Queue<Begun<L>, 32>>,
    trials: &mut u64,
    trace: &mut impl Trace<L>,
) -> Result<(), Full> {
    let split = to_7c.partition_point(|a| a.layer <= Layer::PtSetting);
    let (setting, modifying) = to_7c.split_at(split);
    let mut applied = apply_in_order(s, t, setting, begun, trials, trace);
    if t.can(Capability::ReadsBasePower) {
        s.keep_base_powers();
    }
    for a in modifying {
        if !waits(t, a) {
            applied = applied.and(apply_one(s, t, a, begun, trace));
        }
    }
    applied
}

/// Applies the effects of `to_7c` that waited, in timestamp order.
#[cold]
#[inline(never)]
pub(super) fn after_counters<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    to_7c: &[Apply<L>],
    begun: &mut Option<L::Queue<Begun<L>, 32>>,
    trace: &mut impl Trace<L>,
) -> Result<(), Full> {
    let mut applied = Ok(());
    for a in to_7c {
        if waits(t, a) {
            applied = applied.and(apply_one(s, t, a, begun, trace));
        }
    }
    applied
}
