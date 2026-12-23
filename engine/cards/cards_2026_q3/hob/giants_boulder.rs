// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant's Boulder {1}
//! Artifact
//!
//! When this artifact enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
//! {1}, {T}: Add one mana of any color.
//! {7}, {T}, Sacrifice this artifact: Destroy target permanent.
// End of the generated card header.
// Phase draft ecdec36758fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantsBoulder
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&destroy(target())),
    ])
    .card();
