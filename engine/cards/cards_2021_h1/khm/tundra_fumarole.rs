// Generated from the card store by `just card header`: notes go below the end marker.
//! Tundra Fumarole {1}{R}{R}
//! Snow Sorcery
//!
//! Tundra Fumarole deals 4 damage to target creature or planeswalker. Add {C} for each {S} spent to
//! cast this spell. Until end of turn, you don't lose this mana as steps and phases end. ({S} is
//! mana from a snow source.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TundraFumarole
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE.union(Types::PLANESWALKER),
        )))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            Effect::Mana(ManaGain::Kept {
                player: Players::You,
                color: ManaColor::Colorless,
                amount: Amount::Paid(PaidAmount::SnowManaSpent),
                until: Duration::EndOfTurn,
            }),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
