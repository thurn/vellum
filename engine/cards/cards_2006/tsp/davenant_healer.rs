// Generated from the card store by `just card header`: notes go below the end marker.
//! D'Avenant Healer {1}{W}{W}
//! Creature — Human Cleric Archer, 1/2
//!
//! {T}: This creature deals 1 damage to target attacking or blocking creature.
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (unread 4ba3db307508, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DavenantHealer
    .abilities(&[
        Ability::activated(Cost::TAP)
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
            }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1)),
    ])
    .card();
