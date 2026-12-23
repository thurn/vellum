// Generated from the card store by `just card header`: notes go below the end marker.
//! Raubahn, Bull of Ala Mhigo {1}{R}
//! Legendary Creature — Human Warrior, 2/2
//!
//! Ward—Pay life equal to Raubahn's power.
//! Whenever Raubahn attacks, attach up to one target Equipment you control to target attacking
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaubahnBullOfAlaMhigo
    .abilities(&[
        Ability::ward(Cost::part(&CostPart::LifeFor(&Amount::Power(this())))),
        whenever_attacks(&attach(target(), nth_target(1))).targeting(&[
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()]),
            ),
            TargetSpec::permanent(Filter::All(&[Filter::Attacking, creature()])),
        ]),
    ])
    .card();
