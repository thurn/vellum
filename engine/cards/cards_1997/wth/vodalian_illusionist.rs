// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Illusionist {2}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! {U}{U}, {T}: Target creature phases out. (While it's phased out, it's treated as though it
//! doesn't exist. It phases in before its controller untaps during their next untap step.)
// End of the generated card header.
// Phase draft 2c7bc7470db1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VodalianIllusionist
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&phase_out(target())),
    ])
    .card();
