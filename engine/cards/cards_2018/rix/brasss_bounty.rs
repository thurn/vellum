// Generated from the card store by `just card header`: notes go below the end marker.
//! Brass's Bounty {6}{R}
//! Sorcery
//!
//! For each land you control, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::BrasssBounty
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &TREASURE,
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&TREASURE]);
