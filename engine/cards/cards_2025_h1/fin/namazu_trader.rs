// Generated from the card store by `just card header`: notes go below the end marker.
//! Namazu Trader {3}{B}
//! Creature — Fish Citizen, 3/4
//!
//! When this creature enters, you lose 1 life and create a Treasure token.
//! Whenever this creature attacks, you may sacrifice another creature or artifact. If you do,
//! surveil 2. (Look at the top two cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static TRADE: Effect = sequence(&[
    may(
        you(),
        &sacrifice_another(you(), Filter::Types(Types::CREATURE.union(Types::ARTIFACT))),
    ),
    if_then(if_you_do(), &surveil(you(), 2)),
]);

pub static CARD: CardDef = Printed::NamazuTrader
    .abilities(&[
        when_enters(&sequence(&[
            lose_life(you(), 1),
            create_tokens(you(), &TREASURE, 1),
        ])),
        whenever_attacks(&TRADE),
    ])
    .card()
    .creating(&[&TREASURE]);
