// Generated from the card store by `just card header`: notes go below the end marker.
//! Anowon, the Ruin Sage {3}{B}{B}
//! Legendary Creature — Vampire Shaman, 4/3
//!
//! At the beginning of your upkeep, each player sacrifices a non-Vampire creature of their choice.
// End of the generated card header.
// Provisional (unread 9c8a06510adc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnowonTheRuinSage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &sacrifice_chosen(
                each_player(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Vampire)),
                ]),
                1,
            ),
        ),
    ])
    .card();
