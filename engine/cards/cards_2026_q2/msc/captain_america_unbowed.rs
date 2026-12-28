// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain America, Unbowed {3}{W}
//! Legendary Creature — Human Soldier Hero, 3/4
//!
//! Flash
//! When Captain America enters, Soldiers and Heroes you control gain indestructible until end of
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainAmericaUnbowed
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&modify(
        permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Soldier),
                Filter::Subtype(Subtype::Hero),
            ]),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        Duration::EndOfTurn,
    ))])
    .card();
