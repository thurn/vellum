// Generated from the card store by `just card header`: notes go below the end marker.
//! Amber Gristle O'Maul {3}{R}
//! Legendary Creature — Dwarf Cleric, 3/3
//!
//! Haste
//! Whenever Amber Gristle O'Maul attacks, you may discard your hand. If you do, draw a card for
//! each player being attacked.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::PLAYERS_BEING_ATTACKED;

pub static CARD: CardDef = Printed::AmberGristleOmaul
    .keywords(Keywords::HASTE)
    .abilities(&[
        whenever_attacks(&sequence(&[
            Effect::MayPay {
                player: you(),
                cost: Cost::of_parts(&[CostPart::DiscardHand]),
            },
            if_then(
                if_you_do(),
                &Effect::Draw {
                    player: you(),
                    count: PLAYERS_BEING_ATTACKED,
                },
            ),
        ])),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
