// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotleth Giant {6}{B}
//! Creature — Zombie Giant, 6/5
//!
//! Undergrowth — When this creature enters, it deals 1 damage to target opponent for each creature
//! card in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotlethGiant
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .undergrowth()
        .target(&TargetSpec::opponent())
        .effect(&Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
