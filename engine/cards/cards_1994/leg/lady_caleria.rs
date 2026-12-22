// Generated from the card store by `just card header`: notes go below the end marker.
//! Lady Caleria {3}{G}{G}{W}{W}
//! Legendary Creature — Elf Archer, 3/6
//!
//! {T}: Lady Caleria deals 3 damage to target attacking or blocking creature.
// End of the generated card header.
// Phase draft a667958d921c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LadyCaleria
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();
