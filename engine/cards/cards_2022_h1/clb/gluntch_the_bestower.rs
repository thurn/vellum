// Generated from the card store by `just card header`: notes go below the end marker.
//! Gluntch, the Bestower {1}{G}{W}
//! Legendary Creature — Jellyfish, 0/5
//!
//! Flying
//! At the beginning of your end step, choose a player. They put two +1/+1 counters on a creature
//! they control. Choose a second player to draw a card. Then choose a third player to create two
//! Treasure tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GluntchTheBestower
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&distinct_players(
            &[
                puts_counters_on_own(that_player(), creature(), CounterKind::PlusOne, 2),
                draw(that_player(), 1),
                create_tokens(that_player(), &TREASURE, 2),
            ],
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
