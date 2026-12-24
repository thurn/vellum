// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity Scrounger {2}{B}
//! Artifact Creature — Human Rogue, 1/4
//!
//! {T}: Create a Treasure token. Activate only if a creature died this turn. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 7a7077391d27, rulings, ui): `just set debt` says what is left to settle.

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
