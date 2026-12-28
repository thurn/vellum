// Generated from the card store by `just card header`: notes go below the end marker.
//! Electric Seaweed {2}{R}{R}
//! Creature — Plant Wall, 0/4
//!
//! Defender, haste
//! When this creature enters, until end of turn, whenever another creature dies, this creature
//! deals 1 damage to each non-Wall creature.
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NON_WALL_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Subtype(Subtype::Wall)),
]);

pub static CARD: CardDef = Printed::ElectricSeaweed
    .keywords(Keywords::DEFENDER.union(Keywords::HASTE))
    .abilities(&[
        when_enters(&grant_trigger(2)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(NON_WALL_CREATURE)),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
