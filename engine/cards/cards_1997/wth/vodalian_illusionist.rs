// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Illusionist {2}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! {U}{U}, {T}: Target creature phases out. (While it's phased out, it's treated as though it
//! doesn't exist. It phases in before its controller untaps during their next untap step.)
// End of the generated card header.
// Provisional (unread 2c7bc7470db1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VodalianIllusionist
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&phase_out(target())),
    ])
    .card();
