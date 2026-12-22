// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Skyfish {2}{U}
//! Creature — Fish, 3/1
//!
//! Whenever you draw your second card each turn, this creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 5ee5c1fdd1df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticSkyfish
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
