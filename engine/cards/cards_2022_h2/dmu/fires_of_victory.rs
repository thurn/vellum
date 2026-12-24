// Generated from the card store by `just card header`: notes go below the end marker.
//! Fires of Victory {1}{R}
//! Instant
//!
//! Kicker {2}{U} (You may pay an additional {2}{U} as you cast this spell.)
//! If this spell was kicked, draw a card. Fires of Victory deals damage to target creature or
//! planeswalker equal to the number of cards in your hand.
// End of the generated card header.
// Phase draft aa3f3b9cad69: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiresOfVictory
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            if_then(Condition::Paid(CastingKind::Kicker), &draw(you(), 1)),
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&hand_of(&Players::You)),
            },
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
