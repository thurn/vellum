// Generated from the card store by `just card header`: notes go below the end marker.
//! Lady Caleria {3}{G}{G}{W}{W}
//! Legendary Creature — Elf Archer, 3/6
//!
//! {T}: Lady Caleria deals 3 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread a667958d921c, rulings, ui): `just set debt` says what is left to settle.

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
