// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Eulogist {G}
//! Creature — Elf Shaman, 1/1
//!
//! Sacrifice this creature: You gain 1 life for each Elf card in your graveyard.
// End of the generated card header.
// Phase draft e8726a576742: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
