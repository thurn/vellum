// Generated from the card store by `just card header`: notes go below the end marker.
//! Rattleback Apothecary {2}{B}
//! Creature — Gorgon Warlock, 3/2
//!
//! Deathtouch
//! Whenever you commit a crime, target creature you control gains your choice of menace or lifelink
//! until end of turn. (Targeting opponents, anything they control, and/or cards in their graveyards
//! is a crime.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static APOTHECARY_CHOICE: [Modification; 2] = [
    Modification::AddKeywords(Keywords::MENACE),
    Modification::AddKeywords(Keywords::LIFELINK),
];

pub static CARD: CardDef = Printed::RattlebackApothecary
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            yours(),
        ])))
        .effect(&modify_by_choice(
            target(),
            &APOTHECARY_CHOICE,
            Duration::EndOfTurn,
        ))])
    .card();
