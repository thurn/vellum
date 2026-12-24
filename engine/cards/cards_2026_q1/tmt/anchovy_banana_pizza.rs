// Generated from the card store by `just card header`: notes go below the end marker.
//! Anchovy & Banana Pizza {2}{B}{B}
//! Artifact — Food
//!
//! When this artifact enters, destroy target creature.
//! {2}, {T}, Sacrifice this artifact: You gain 3 life.
// End of the generated card header.
// Provisional (unread 3454a7e42e75, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnchovyBananaPizza
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
