// Generated from the card store by `just card header`: notes go below the end marker.
//! Broadside Barrage {1}{U}{R}
//! Instant
//!
//! Broadside Barrage deals 5 damage to target creature or planeswalker. Draw a card, then discard a
//! card.
// End of the generated card header.
// Provisional (unread e8a35cb0aade, rulings, ui): `just set debt` says what is left to settle.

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
