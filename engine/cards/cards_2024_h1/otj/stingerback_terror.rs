// Generated from the card store by `just card header`: notes go below the end marker.
//! Stingerback Terror {2}{R}{R}
//! Creature — Scorpion Dragon, 7/7
//!
//! Flying, trample
//! This creature gets -1/-1 for each card in your hand.
//! Plot {2}{R} (You may pay {2}{R} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Phase draft 88af326d3bbf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingerbackTerror
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                PtSigns::Minus,
            )],
        }),
        Ability::plot(mana("{2}{R}")),
    ])
    .card();
