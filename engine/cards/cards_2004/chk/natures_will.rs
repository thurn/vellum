// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Will {2}{G}{G}
//! Enchantment
//!
//! Whenever one or more creatures you control deal combat damage to a player, tap all lands that
//! player controls and untap all lands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::NaturesWill
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        Effect::Tap(permanents_controlled_by(
            &that_player(),
            Filter::Types(Types::LAND),
        )),
        Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
