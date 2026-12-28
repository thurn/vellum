// Generated from the card store by `just card header`: notes go below the end marker.
//! Pardic Swordsmith {2}{R}
//! Creature — Dwarf, 1/1
//!
//! {R}, Discard a card at random: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PardicSwordsmith
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::discard_at_random(1)])).effect(
            &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
