// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Hills Stalwart {4}{R}
//! Creature — Dwarf Warrior, 4/5
//!
//! Reach, trample
//! When this creature enters, attach target Equipment you control to up to one target creature you
//! control.
// End of the generated card header.
// Provisional (unread 2ff0bef2db07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronHillsStalwart
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::Whose(&Players::You),
                ]),
            ),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&attach(target(), nth_target(1)))])
    .card();
