// Generated from the card store by `just card header`: notes go below the end marker.
//! Niall Silvain {G}{G}{G}
//! Creature — Ouphe, 2/2
//!
//! {G}{G}{G}{G}, {T}: Regenerate target creature.
// End of the generated card header.
// Phase draft b2ab8ef66904: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NiallSilvain
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{G}{G}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&regenerate(target())),
    ])
    .card();
