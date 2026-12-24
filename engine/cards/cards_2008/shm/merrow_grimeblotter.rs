// Generated from the card store by `just card header`: notes go below the end marker.
//! Merrow Grimeblotter {3}{U/B}
//! Creature — Merfolk Wizard, 2/2
//!
//! {1}{U/B}, {Q}: Target creature gets -2/-0 until end of turn. ({Q} is the untap symbol.)
// End of the generated card header.
// Phase draft 35d2a8addad1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerrowGrimeblotter
    .abilities(&[
        Ability::activated(Cost::of(mana("{U/B}{1}"), &[CostPart::UNTAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
