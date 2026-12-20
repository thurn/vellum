// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimson Manticore {2}{R}{R}
//! Creature — Manticore, 2/2
//!
//! Flying
//! {R}, {T}: This creature deals 1 damage to target attacking or blocking creature.
// End of the generated card header.
// Phase draft 9deb329b97a9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrimsonManticore
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            })],
    )
    .card();
