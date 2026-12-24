// Generated from the card store by `just card header`: notes go below the end marker.
//! Blighted Steppe
//! Land
//!
//! {T}: Add {C}.
//! {3}{W}, {T}, Sacrifice this land: You gain 2 life for each creature you control.
// End of the generated card header.
// Provisional (unread a94dc913c609, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightedSteppe
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{3}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            ),
        }),
    ])
    .card();
