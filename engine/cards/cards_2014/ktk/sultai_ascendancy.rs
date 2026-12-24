// Generated from the card store by `just card header`: notes go below the end marker.
//! Sultai Ascendancy {B}{G}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, surveil 2. (Look at the top two cards of your library, then put
//! any number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread d2cf3b65b633, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SultaiAscendancy
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&surveil(you(), 2)),
    ])
    .card();
