// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaya's Firenado {4}{R}
//! Sorcery
//!
//! Jaya's Firenado deals 5 damage to target creature or planeswalker. Scry 1. (Look at the top card
//! of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 2d5b115a73b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JayasFirenado
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            scry(you(), 1),
        ]))])
    .card();
