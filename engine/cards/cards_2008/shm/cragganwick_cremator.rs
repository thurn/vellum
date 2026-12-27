// Generated from the card store by `just card header`: notes go below the end marker.
//! Cragganwick Cremator {2}{R}{R}
//! Creature — Giant Shaman, 5/4
//!
//! When this creature enters, discard a card at random. If you discard a creature card this way,
//! this creature deals damage equal to that card's power to target player or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CragganwickCremator
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            discard_at_random(you(), Amount::Fixed(1)),
            if_then(
                Condition::CardIs(those(), creature()),
                &Effect::DealDamage {
                    to: Recipients::target(vellum_card::SpecIx::new(0)),
                    amount: Amount::Power(those()),
                },
            ),
        ]))])
    .card();
