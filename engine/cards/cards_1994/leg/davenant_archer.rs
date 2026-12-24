// Generated from the card store by `just card header`: notes go below the end marker.
//! D'Avenant Archer {2}{W}
//! Creature — Human Soldier Archer, 1/2
//!
//! {T}: This creature deals 1 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 0eda365ac113, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DavenantArcher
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
            amount: Amount::Fixed(1),
        })])
    .card();
