// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Pyrogenius {4}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 5
//!
//! +2: Chandra deals 2 damage to each opponent.
//! −3: Chandra deals 4 damage to target creature.
//! −10: Chandra deals 6 damage to target player or planeswalker and each creature that player or
//! that planeswalker's controller controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::SpecIx;

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandraPyrogenius
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        }),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::activated(Cost::loyalty(-10))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&Effect::DealDamage {
                to: target_and_their_creatures(SpecIx::new(0)),
                amount: Amount::Fixed(6),
            }),
    ])
    .card();
