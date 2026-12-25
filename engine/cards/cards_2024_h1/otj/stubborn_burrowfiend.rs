// Generated from the card store by `just card header`: notes go below the end marker.
//! Stubborn Burrowfiend {1}{G}
//! Creature — Badger Beast Mount, 2/2
//!
//! Whenever this creature becomes saddled for the first time each turn, mill two cards, then this
//! creature gets +X/+X until end of turn, where X is the number of creature cards in your
//! graveyard.
//! Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_CARDS: Amount = Amount::Count(&cards_in(Zone::Graveyard, &Players::You, creature()));

pub static CARD: CardDef = Printed::StubbornBurrowfiend
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_SADDLED)
            .first_time_each_turn()
            .effect(&sequence(&[
                mill(you(), 2),
                modify(
                    this(),
                    &[Modification::plus_pt_by(&CREATURE_CARDS, &CREATURE_CARDS)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::saddle(2),
    ])
    .card();
