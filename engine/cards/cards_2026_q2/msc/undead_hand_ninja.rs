// Generated from the card store by `just card header`: notes go below the end marker.
//! Undead Hand Ninja {1}{B}
//! Creature — Zombie Ninja Villain, 2/1
//!
//! Deathtouch
//! Whenever one or more creature cards leave your graveyard, each opponent loses 1 life and you
//! gain 1 life.
// End of the generated card header.
// Provisional (unread efced61913c2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::UndeadHandNinja
        .keywords(Keywords::DEATHTOUCH)
        .abilities(&[
            Ability::triggered(
                &const {
                    Trigger::leaves_graveyard(Players::You, Filter::Types(Types::CREATURE))
                        .batched()
                },
            )
            .effect(&sequence(&[
                lose_life(each_opponent(), 1),
                gain_life(you(), 1),
            ])),
        ])
        .wordings(&[Wording::of(0).joined(&[Join::And])])
        .card();
