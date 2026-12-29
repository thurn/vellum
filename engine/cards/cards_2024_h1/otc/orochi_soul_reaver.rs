// Generated from the card store by `just card header`: notes go below the end marker.
//! Orochi Soul-Reaver {5}{B}
//! Creature — Snake Ninja Rogue, 5/4
//!
//! Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever one or more creatures you control deal combat damage to a player, create a Treasure
//! token and manifest the top card of that player's library. (Put it onto the battlefield face down
//! as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{FaceDownWay, Manifest};

pub static CARD: CardDef = Printed::OrochiSoulReaver
    .abilities(&[
        Ability::ninjutsu(mana("{3}{B}")),
        Ability::triggered(&Trigger::combat_damage_batch(
            creature_you_control(),
            Players::EachPlayer,
        ))
        .effect(&sequence(&[
            create_tokens(you(), &TREASURE, 1),
            Effect::Manifest(Manifest {
                player: Players::You,
                cards: top_of_library(&Players::ThatPlayer, 1),
                way: FaceDownWay::Manifest,
            }),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
