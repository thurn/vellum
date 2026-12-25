// Generated from the card store by `just card header`: notes go below the end marker.
//! Saruli Gatekeepers {3}{G}
//! Creature — Elf Warrior, 2/4
//!
//! When this creature enters, if you control two or more Gates, you gain 7 life.
// End of the generated card header.
// Provisional (unread 2768b8b678c3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaruliGatekeepers
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Gate),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&gain_life(you(), 7))])
    .card();
