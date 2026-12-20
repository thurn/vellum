// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Mastermind {U}{U}
//! Creature — Vedalken Wizard, 1/2
//!
//! {U}, {T}: Return target permanent you control to its owner's hand.
// End of the generated card header.
// Phase draft 8532a866e036: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenMastermind
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Whose(&Players::You),
            ))
            .effect(&return_to_hand(target()))],
    )
    .card();
