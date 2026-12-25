// Generated from the card store by `just card header`: notes go below the end marker.
//! Werefox Bodyguard {1}{W}{W}
//! Creature — Elf Fox Knight, 2/2
//!
//! Flash
//! When this creature enters, exile up to one other target non-Fox creature until this creature
//! leaves the battlefield.
//! {1}{W}, Sacrifice this creature: You gain 2 life.
// End of the generated card header.
// Provisional (unread ddeb7f1546ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WerefoxBodyguard
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Fox)),
                    ]),
                )
                .other(),
            )
            .effect(&exile_until_this_leaves(target())),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 2)),
    ])
    .card();
