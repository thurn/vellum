// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Elite {2}{B}
//! Creature — Zombie, 1/1
//!
//! This creature gets +1/+1 for each creature card in your graveyard.
// End of the generated card header.
// Phase draft cbe050e4d824: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianasElite
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
            PtSigns::Plus,
        )],
    })])
    .card();
