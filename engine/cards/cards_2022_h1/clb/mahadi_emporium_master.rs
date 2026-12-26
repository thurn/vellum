// Generated from the card store by `just card header`: notes go below the end marker.
//! Mahadi, Emporium Master {1}{B}{R}
//! Legendary Creature — Devil, 3/3
//!
//! At the beginning of your end step, create a Treasure token for each creature that died this
//! turn. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 047d45cc8af3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::MahadiEmporiumMaster
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&TREASURE]);
