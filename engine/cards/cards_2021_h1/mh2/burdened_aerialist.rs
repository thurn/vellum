// Generated from the card store by `just card header`: notes go below the end marker.
//! Burdened Aerialist {2}{U}
//! Creature — Human Pirate, 3/1
//!
//! When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! Whenever you sacrifice a token, this creature gains flying until end of turn.
// End of the generated card header.
// Phase draft db3d693e22c7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::BurdenedAerialist
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 1)),
        Ability::triggered(
            &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(Filter::Token)) },
        )
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
