// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrotechnic Performer {1}{R}
//! Creature — Lizard Assassin, 3/2
//!
//! Disguise {R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it
//! face up any time for its disguise cost.)
//! Whenever this creature or another creature you control is turned face up, that creature deals
//! damage equal to its power to each opponent.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Whenever this creature or another creature you control is turned face up."
const YOUR_CREATURE_TURNED_UP: Trigger = Trigger::of(
    TriggerEvent::TurnedFaceUp,
    Subject::ThisOr(creature_you_control()),
);

pub static CARD: CardDef = Printed::PyrotechnicPerformer
    .abilities(&[
        Ability::triggered(&YOUR_CREATURE_TURNED_UP).effect(&Effect::Damage(
            DamageInstruction::DealDamageFrom {
                from: Objects::TriggeredOn,
                to: &Recipients::Players(Players::EachOpponent),
                amount: Amount::Power(Objects::TriggeredOn),
            },
        )),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{R}")))])
    .card();
