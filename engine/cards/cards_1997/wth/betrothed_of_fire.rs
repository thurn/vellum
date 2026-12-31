// Generated from the card store by `just card header`: notes go below the end marker.
//! Betrothed of Fire {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Sacrifice an untapped creature: Enchanted creature gets +2/+0 until end of turn.
//! Sacrifice enchanted creature: Creatures you control get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BetrothedOfFire
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Tapped),
        ]))]))
        .effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE_ENCHANTED])).effect(&modify(
            permanents(creature_you_control()),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
