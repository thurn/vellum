// Generated from the card store by `just card header`: notes go below the end marker.
//! Antler Skulkin {5}
//! Artifact Creature — Scarecrow, 3/3
//!
//! {2}: Target white creature gains persist until end of turn. (When it dies, if it had no -1/-1
//! counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on
//! it.)
// End of the generated card header.
// Provisional (unread fbf1c2050c68, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AntlerSkulkin
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[Ability::persist()])
    .card();
