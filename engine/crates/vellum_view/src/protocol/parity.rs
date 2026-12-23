//! The labels of the odd-or-even catalog.

use vellum_card::Keywords;
use vellum_engine::card::Types;
use vellum_engine::layout::Layout;
use vellum_engine::observation::Observation;
use vellum_engine::table::GameTable;
use vellum_messages::{Arg, Msg};

/// "Odd: 2 of yours, 1 of theirs": the parity numbered `n` and how many creatures on the
/// battlefield with a mana value of it would be destroyed, the viewer's and everyone else's,
/// which is what choosing it is about. An indestructible creature is not destroyed
/// (see CR 702.12b).
pub(super) fn label<L: Layout>(t: &GameTable, obs: Observation<'_, L>, n: u8) -> String {
    let even = n == 1;
    let (mut yours, mut theirs) = (0_u64, 0_u64);
    for &slot in obs.battlefield() {
        let s = obs.shown();
        if !s.types(t, slot).intersects(Types::CREATURE)
            || s.mana_value(t, slot).is_multiple_of(2) != even
            || s.keywords(t, slot).intersects(Keywords::INDESTRUCTIBLE)
        {
            continue;
        }
        let count = if obs.controller(slot) == obs.viewer() {
            &mut yours
        } else {
            &mut theirs
        };
        *count = count.saturating_add(s.multiplicity(slot));
    }
    let number = |n: u64| Arg::Number(i64::try_from(n).unwrap_or(i64::MAX));
    let parity = vellum_engine::chosen::PARITIES[usize::from(n)];
    let label = Msg::prompt_parity_option(parity, number(yours), number(theirs));
    crate::english().format(&label)
}
