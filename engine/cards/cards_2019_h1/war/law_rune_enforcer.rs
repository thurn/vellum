// Generated from the card store by `just card header`: notes go below the end marker.
//! Law-Rune Enforcer {W}
//! Creature — Human Soldier, 1/2
//!
//! {1}, {T}: Tap target creature with mana value 2 or greater.
// End of the generated card header.
// Phase draft 3cf9881e7229: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LawRuneEnforcer
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_least(2)]),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
