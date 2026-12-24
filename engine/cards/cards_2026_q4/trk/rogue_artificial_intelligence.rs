// Generated from the card store by `just card header`: notes go below the end marker.
//! Rogue Artificial Intelligence {4}{B}{B}
//! Artifact Creature — Construct, 6/5
//!
//! When this creature enters, choose one —
//! • You gain 3 life.
//! • Surveil 2. (Look at the top two cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 78a82ac00562, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RogueArtificialIntelligence
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&gain_life(you(), 3), &[]),
            Mode::new(&surveil(you(), 2), &[]),
        ])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
