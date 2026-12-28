// Generated from the card store by `just card header`: notes go below the end marker.
//! Daredevil, Fearless Fighter {2}{R}
//! Legendary Creature — Human Hero, 3/3
//!
//! Whenever a source you control deals damage to you, Daredevil deals that much damage to target
//! opponent.
//! Whenever Daredevil attacks, exile the top card of your library. Daredevil deals damage to you
//! equal to that card's mana value. You may play it this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::DaredevilFearlessFighter
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage_to(
            Subject::A(Filter::Whose(&Players::You)),
            Players::You,
            false,
        ))
        .target(&TargetSpec::opponent())
        .effect(&Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Carried,
        }),
        whenever_attacks(&sequence(&[
            exile(top_of_library(&you(), 1)),
            Effect::DealDamage {
                to: Recipients::Players(you()),
                amount: Amount::ManaValue(those()),
            },
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card();
