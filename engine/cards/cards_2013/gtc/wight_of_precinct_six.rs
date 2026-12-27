// Generated from the card store by `just card header`: notes go below the end marker.
//! Wight of Precinct Six {1}{B}
//! Creature — Zombie, 1/1
//!
//! This creature gets +1/+1 for each creature card in your opponents' graveyards.
// End of the generated card header.
// Provisional (unread 714f14aecaf2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WightOfPrecinctSix
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachOpponent,
                Filter::Types(Types::CREATURE),
            )),
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachOpponent,
                Filter::Types(Types::CREATURE),
            )),
            PtSigns::Plus,
        )],
    })])
    .card();
