//! Witnesses for instructions that deal damage.

use vellum_scenario::Permanent;

use super::Witness;
use crate::names;

/// `Effect::DealDamage` to a creature: player 1's 2/10 with no abilities, which survives up to
/// nine damage, so the damage marked on it, which the snapshot shows, is the amount dealt.
/// Every creature in the opening positions dies to two or three damage, and then a neighbour
/// that deals one more or one less ends the same.
pub(super) const LARGE_CREATURE: Witness = Witness {
    words: "with a creature of toughness 10",
    mine: &[],
    theirs: &[Permanent::new(names::INDOMITABLE_ANCIENTS)],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};
