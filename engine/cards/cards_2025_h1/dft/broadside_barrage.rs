// Generated from the card store by `just card header`: notes go below the end marker.
//! Broadside Barrage {1}{U}{R}
//! Instant
//!
//! Broadside Barrage deals 5 damage to target creature or planeswalker. Draw a card, then discard a
//! card.
// End of the generated card header.
// Phase draft e8a35cb0aade: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BroadsideBarrage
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
            draw(you(), 1),
            discard(you(), 1),
        ]))])
    .card();
