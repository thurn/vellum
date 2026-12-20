// Generated from the card store by `just card header`: notes go below the end marker.
//! Obyra's Attendants {4}{U}
//! Creature — Faerie Wizard, 3/4
//!
//! Flying
//!
//! Desperate Parry {1}{U}
//! Instant — Adventure
//!
//! Target creature gets -4/-0 until end of turn. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Phase draft e810dc017757: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ObyrasAttendants,
    PrintedShape::ObyrasAttendants,
    &[
        Printed::ObyrasAttendants.keywords(Keywords::FLYING),
        Printed::DesperateParry.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-4, 0)],
                Duration::EndOfTurn,
            ))]),
    ],
);
