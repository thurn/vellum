// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity Scrounger {2}{B}
//! Artifact Creature — Human Rogue, 1/4
//!
//! {T}: Create a Treasure token. Activate only if a creature died this turn. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Phase draft 7a7077391d27: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::UndercityScrounger
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
