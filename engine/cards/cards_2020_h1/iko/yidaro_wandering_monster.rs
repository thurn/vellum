// Generated from the card store by `just card header`: notes go below the end marker.
//! Yidaro, Wandering Monster {5}{R}{R}
//! Legendary Creature — Dinosaur Turtle, 8/8
//!
//! Trample, haste
//! Cycling {1}{R}
//! When you cycle this card, shuffle it into your library from your graveyard. If you've cycled a
//! card named Yidaro, Wandering Monster four or more times this game, put it onto the battlefield
//! from your graveyard instead. (Do this before you draw.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The ability resolves before the cycling ability's draw, and its card moves only from the
/// graveyard. With fewer than four cycles the library is shuffled even if the card has left the
/// graveyard (the card's ruling).
pub static CARD: CardDef = Printed::YidaroWanderingMonster
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::cycling(mana("{1}{R}")),
        Ability::when_cycled(&if_else(
            Condition::CycledThisNameAtLeast(4),
            &put_onto_battlefield(&onto_battlefield(Objects::TriggeredOnIn(Zone::Graveyard))),
            &Effect::ShuffleInto {
                player: you(),
                cards: Objects::TriggeredOnIn(Zone::Graveyard),
            },
        )),
    ])
    .flavor_words(&[FlavorWord::instead_if(1, "")])
    .card();
