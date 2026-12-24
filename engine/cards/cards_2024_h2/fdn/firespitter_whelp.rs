// Generated from the card store by `just card header`: notes go below the end marker.
//! Firespitter Whelp {2}{R}
//! Creature — Dragon, 2/2
//!
//! Flying
//! Whenever you cast a noncreature or Dragon spell, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const { Filter::AnyOf(&[noncreature(), Filter::Subtype(Subtype::Dragon)]) },
);

pub static CARD: CardDef = Printed::FirespitterWhelp
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        })],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
