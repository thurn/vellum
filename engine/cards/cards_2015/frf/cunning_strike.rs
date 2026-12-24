// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Strike {3}{U}{R}
//! Instant
//!
//! Cunning Strike deals 2 damage to target creature and 2 damage to target player or planeswalker.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 3b3827e68964, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CunningStrike
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ),
        ])
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Fixed(2),
            },
            draw(you(), 1),
        ]))])
    .card();
