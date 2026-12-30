// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Trap Door Spider {1}{R}{G}
//! Creature — Spider, 2/3
//!
//! {1}{R}{G}, {T}: Exile this creature and target creature without flying that's attacking you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantTrapDoorSpider
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                    Filter::AttackingPlayer(&Players::You),
                ]),
            ))
            .effect(&exile(Objects::And(&this(), &target()))),
    ])
    .card();
