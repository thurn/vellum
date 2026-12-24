// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Eulogist {G}
//! Creature — Elf Shaman, 1/1
//!
//! Sacrifice this creature: You gain 1 life for each Elf card in your graveyard.
// End of the generated card header.
// Provisional (unread e8726a576742, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishEulogist
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Subtype(Subtype::Elf),
            )),
        }),
    ])
    .card();
