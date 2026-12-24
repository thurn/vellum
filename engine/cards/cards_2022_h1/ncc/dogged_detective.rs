// Generated from the card store by `just card header`: notes go below the end marker.
//! Dogged Detective {1}{B}
//! Creature — Human Rogue, 2/1
//!
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
//! Whenever an opponent draws their second card each turn, you may return this card from your
//! graveyard to your hand.
// End of the generated card header.
// Phase draft 7394d7281267: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoggedDetective
    .abilities(&[
        when_enters(&surveil(you(), 2)),
        Ability::triggered(&const { Trigger::draws_nth(Players::EachOpponent, 2) })
            .in_graveyard()
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
