// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenetic Ogre {4}{R}
//! Creature — Ogre, 2/3
//!
//! {R}, Discard a card at random: This creature gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreneticOgre
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::discard_at_random(1)])).effect(
            &modify(this(), &[Modification::ModifyPt(3, 0)], Duration::EndOfTurn),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
