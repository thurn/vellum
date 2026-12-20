// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacellum Archers {2}{G}
//! Creature — Elf Archer, 2/3
//!
//! {R}{W}, {T}: This creature deals 2 damage to target attacking or blocking creature.
// End of the generated card header.
// Phase draft 39e10d3972a5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacellumArchers
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
