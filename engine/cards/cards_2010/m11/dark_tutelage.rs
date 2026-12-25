// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Tutelage {2}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, reveal the top card of your library and put that card into your
//! hand. You lose life equal to its mana value.
// End of the generated card header.
// Provisional (unread 92af424c1f4b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkTutelage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            reveal(top_of_library(&you(), 1)),
            return_to_hand(those()),
            Effect::LoseLife {
                player: you(),
                amount: Amount::ManaValue(those()),
            },
        ])),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop])
        .refers(&[
            (0, Reference::That(ReferenceNoun::Card)),
            (1, Reference::It),
        ])])
    .card();
