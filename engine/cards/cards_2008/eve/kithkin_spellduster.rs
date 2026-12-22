// Generated from the card store by `just card header`: notes go below the end marker.
//! Kithkin Spellduster {4}{W}
//! Creature — Kithkin Wizard, 2/3
//!
//! Flying
//! {1}{W}, Sacrifice this creature: Destroy target enchantment.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Phase draft 89fa06f4230d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KithkinSpellduster
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
        Ability::persist(),
    ])
    .card();
