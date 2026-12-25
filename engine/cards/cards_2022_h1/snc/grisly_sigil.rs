// Generated from the card store by `just card header`: notes go below the end marker.
//! Grisly Sigil {B}
//! Sorcery
//!
//! Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When
//! you do, copy this spell and you may choose a new target for the copy.)
//! Choose target creature or planeswalker. If it was dealt noncombat damage this turn, Grisly Sigil
//! deals 3 damage to it and you gain 3 life. Otherwise, Grisly Sigil deals 1 damage to it and you
//! gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn deal(amount: u8) -> Effect {
    Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Fixed(amount),
    }
}

pub static CARD: CardDef = Printed::GrislySigil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&if_else(
            Condition::Is(target(), Filter::DealtNoncombatDamageThisTurn),
            &sequence(&[deal(3), gain_life(you(), 3)]),
            &sequence(&[deal(1), gain_life(you(), 1)]),
        ))])
    .casting(&[CastingOption::Casualty(1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
