// Generated from the card store by `just card header`: notes go below the end marker.
//! Vial Smasher the Fierce {1}{B}{R}
//! Legendary Creature — Goblin Berserker, 2/3
//!
//! Whenever you cast your first spell each turn, choose an opponent at random. Vial Smasher deals
//! damage equal to that spell's mana value to that player or a planeswalker that player controls.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DEAL_RANDOM_DAMAGE: Effect = sequence(&[
    Effect::Choice(ChoiceEffect::OpponentAtRandom {
        not_attacked_last_combat: false,
    }),
    Effect::Damage(DamageInstruction::DealDamageToPlayerOrPlaneswalker {
        player: Players::Chosen,
        amount: Amount::ManaValue(Objects::TriggeredOn),
    }),
]);

pub static CARD: CardDef = Printed::VialSmasherTheFierce
    .abilities(&[
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
        )
        .effect(&DEAL_RANDOM_DAMAGE),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
