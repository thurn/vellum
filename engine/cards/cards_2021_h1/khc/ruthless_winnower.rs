// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Winnower {3}{B}{B}
//! Creature — Elf Rogue, 4/4
//!
//! At the beginning of each player's upkeep, that player sacrifices a non-Elf creature of their
//! choice.
// End of the generated card header.
// Provisional (unread 31cd086c7886, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuthlessWinnower
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sacrifice_chosen(
                that_player(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Elf)),
                ]),
                1,
            ),
        ),
    ])
    .card();
