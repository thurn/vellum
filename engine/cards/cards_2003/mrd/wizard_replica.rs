// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizard Replica {3}
//! Artifact Creature — Wizard, 1/3
//!
//! Flying
//! {U}, Sacrifice this creature: Counter target spell unless its controller pays {2}.
// End of the generated card header.
// Provisional (unread 73926655c204, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WizardReplica
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{2}"))),
    ])
    .card();
