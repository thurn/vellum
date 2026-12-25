// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Shrine Keeper {R}
//! Creature — Elemental, 1/1
//!
//! Menace
//! {7}{R}, {T}, Sacrifice this creature: It deals 3 damage to each of up to two target creatures.
// End of the generated card header.
// Provisional (unread f2e8df089bc5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireShrineKeeper
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{7}{R}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::up_to(
        2,
        TargetKind::Permanent,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Fixed(3),
    })])
    .card();
