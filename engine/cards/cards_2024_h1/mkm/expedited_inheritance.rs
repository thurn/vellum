// Generated from the card store by `just card header`: notes go below the end marker.
//! Expedited Inheritance {R}{R}
//! Enchantment
//!
//! Whenever a creature is dealt damage, its controller may exile that many cards from the top of
//! their library. They may play those cards until the end of their next turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const A_CREATURE_IS_DEALT_DAMAGE: Trigger =
    Trigger::is_dealt_damage(vellum_card::Subject::A(creature()), false);

pub static CARD: CardDef = Printed::ExpeditedInheritance
    .abilities(
        &[Ability::triggered(&A_CREATURE_IS_DEALT_DAMAGE).effect(&may(
            Players::ControllerOf(Objects::TriggeredOn),
            &sequence(&[
                exile(top_of_library_amount(
                    &Players::ControllerOf(Objects::TriggeredOn),
                    &Amount::Carried,
                )),
                Effect::PermitCast {
                    player: Players::ControllerOf(Objects::TriggeredOn),
                    cards: those(),
                    duration: Duration::EndOfTheirNextTurn,
                    terms: CastTerms::PLAIN.played(),
                },
            ]),
        ))],
    )
    .card();
