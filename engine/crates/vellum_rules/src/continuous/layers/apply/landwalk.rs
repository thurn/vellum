//! Taking every landwalk ability from a permanent in layer 6: "Target creature loses all landwalk
//! abilities until end of turn."
//!
//! Implements: none. Applies the change for the layer effects in the parent module.

use vellum_kernel::derive::Rederive;

use vellum_card::{BlockedBy, Governed};

use crate::card::{Ability, AbilityIx, Keywords, Objects};
use crate::continuous::combat_rules::is_landwalk;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::AbilityMask;
use crate::table::GameTable;

/// Whether `ability` gives the permanent that has it a landwalk with no keyword of its own, as
/// "nonbasic landwalk" (see [CR 702.14a]). One that gives it to other creatures, as an
/// Equipment's does, is not an ability of those creatures here.
///
/// [CR 702.14a]: https://yawgatog.com/resources/magic-rules/#R70214a
fn says_landwalk(ability: &Ability) -> bool {
    matches!(
        ability.rule().map(|rule| rule.what),
        Some(Governed::BlockedBy {
            attackers: Objects::This,
            by: BlockedBy::DefendingPlayerControls(filter),
            ..
        }) if is_landwalk(filter)
    )
}

/// Removes every landwalk ability the permanent at `i` has now (see [CR 613.1f]): the landwalk
/// keywords, its printed abilities that say another landwalk, and any granted one. One granted
/// with a later timestamp stays (see [CR 613.7]).
///
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
/// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "the layers read a permanent's printed face up, by each ability's place on it"
)]
pub(super) fn lose<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    i: usize,
) -> Result<(), Full> {
    let slot = s.battlefield()[i];
    let mut granted = s.rows()[i].granted;
    let mut bits = granted;
    while !bits.is_empty() {
        let k = bits.lowest();
        bits = bits.without_lowest();
        if s.grant_rows()
            .get(k)
            .and_then(|row| row.ability(t))
            .is_some_and(says_landwalk)
        {
            granted = granted.without_row(k);
        }
    }
    let mut lost = s.rows()[i].lost;
    let face = s.definition(slot).face(t);
    for (idx, ability) in face.abilities.iter().enumerate() {
        if says_landwalk(ability) {
            let ix = AbilityIx::new(u8::try_from(idx).map_err(|_| Full::here())?);
            lost = lost.with(ix).ok_or(Full::here())?;
        }
    }
    let d = &mut s.results()[i];
    d.keywords = d.keywords.minus(Keywords::ANY_LANDWALK);
    d.granted = granted;
    d.lost = lost;
    Ok(())
}
