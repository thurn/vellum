// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironhoof Boar {5}{R}
//! Artifact Creature — Boar, 5/4
//!
//! Trample, haste
//! Channel — {1}{R}, Discard this card: Target creature gets +3/+1 and gains trample until end of
//! turn.
// End of the generated card header.
// Provisional (unread ee3104ce5241, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronhoofBoar
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::channel(mana("{1}{R}"))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
