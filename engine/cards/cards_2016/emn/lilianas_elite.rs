// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Elite {2}{B}
//! Creature — Zombie, 1/1
//!
//! This creature gets +1/+1 for each creature card in your graveyard.
// End of the generated card header.
// Provisional (unread cbe050e4d824, rulings, ui): `just set debt` says what is left to settle.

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
