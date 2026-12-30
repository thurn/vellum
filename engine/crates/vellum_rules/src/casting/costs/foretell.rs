//! The casting options a foretold card may be cast with.
//!
//! Implements: CR 702.143d

use vellum_card::PermitStatus;

use crate::card::{Castings, Condition, Face};
use crate::table::GameTable;

/// The sets of a face's casting options that a card cast under a foretold permission may use:
/// its foretell cost, with any of its additional costs (see [CR 702.143a]): "They may cast
/// that card after the current turn has ended by paying any foretell cost it has rather than
/// paying that spell's mana cost." An effect may have given the card a foretell cost that its face does not
/// list, which the permission's `status` says ([CR 702.143d]): "That effect may give the card a
/// foretell cost." Out of line: only a foretold card comes here.
///
/// [CR 702.143a]: https://yawgatog.com/resources/magic-rules/#R702143a
/// [CR 702.143d]: https://yawgatog.com/resources/magic-rules/#R702143d
#[cold]
#[inline(never)]
pub(in crate::casting) fn foretold_sets<'a>(
    t: &GameTable,
    status: PermitStatus,
    face: &'a Face,
    meets_condition: impl Fn(&Condition) -> bool + 'a,
) -> Vec<Castings> {
    if status == PermitStatus::ForetoldForLess {
        // A card with no mana cost has a foretell cost that can't be paid either (see CR 118.6).
        let given = t.keyed_grants().foretell().filter(|_| face.has_mana_cost);
        let mut sets = given.map_or_else(Vec::new, |number| {
            super::option_sets::<false>(face, true, || false, &meets_condition)
                .map(|costs| costs.with_keyed(number))
                .collect::<Vec<_>>()
        });
        // An effect may have had a card with a foretell of its own become foretold: "any foretell
        // cost it has".
        sets.extend(super::option_sets_for::<false, true, false>(
            face,
            false,
            || false,
            &meets_condition,
        ));
        return sets;
    }
    super::option_sets_for::<false, true, false>(face, false, || false, meets_condition).collect()
}
