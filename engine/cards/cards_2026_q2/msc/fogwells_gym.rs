// Generated from the card store by `just card header`: notes go below the end marker.
//! Fogwell's Gym
//! Land
//!
//! {T}: Add {R}. This land deals 1 damage to you.
//! {2}{R}, {T}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (unread bfc94dcfb93b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FogwellsGym
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Red)),
                deal_damage_to(you(), 1),
            ]),
        ),
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
