// Generated from the card store by `just card header`: notes go below the end marker.
//! Ertai, Wizard Adept {2}{U}
//! Legendary Creature — Human Wizard, 1/1
//!
//! {2}{U}{U}, {T}: Counter target spell.
// End of the generated card header.
// Phase draft 8a652c4a0e10: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErtaiWizardAdept
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
    ])
    .card();
