// Generated from the card store by `just card header`: notes go below the end marker.
//! Worldfire {6}{R}{R}{R}
//! Sorcery
//!
//! Exile all permanents. Exile all cards from all hands and graveyards. Each player's life total
//! becomes 1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Worldfire
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(permanents(Filter::Any)),
        exile(Objects::And(
            &hand_of(&Players::EachPlayer),
            &graveyard_of(&Players::EachPlayer),
        )),
        set_life(each_player(), Amount::Fixed(1)),
    ]))])
    .card();
