// Generated from the card store by `just card header`: notes go below the end marker.
//! Dismissive Pyromancer {1}{R}
//! Creature — Human Wizard, 2/2
//!
//! {R}, {T}, Discard a card: Draw a card.
//! {2}{R}, {T}, Sacrifice this creature: It deals 4 damage to target creature.
// End of the generated card header.
// Provisional (unread 84b93132e619, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DismissivePyromancer
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{R}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        }),
    ])
    .card();
