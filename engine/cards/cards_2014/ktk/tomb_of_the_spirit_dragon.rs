// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomb of the Spirit Dragon
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: You gain 1 life for each colorless creature you control.
// End of the generated card header.
// Provisional (unread bcb839786c5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TombOfTheSpiritDragon
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colorless,
            ]))),
        }),
    ])
    .card();
