// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramunap Ruins
//! Land — Desert
//!
//! {T}: Add {C}.
//! {T}, Pay 1 life: Add {R}.
//! {2}{R}{R}, {T}, Sacrifice a Desert: This land deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (unread 8de2ce1b8206, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RamunapRuins
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet::one(ManaColor::Red),
        ),
        Ability::activated(Cost::of(
            mana("{2}{R}{R}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Desert)),
            ],
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        }),
    ])
    .card();
