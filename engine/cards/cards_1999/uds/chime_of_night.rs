// Generated from the card store by `just card header`: notes go below the end marker.
//! Chime of Night {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura is put into a graveyard from the battlefield, destroy target nonblack creature.
// End of the generated card header.
// Provisional (unread 31290191b3ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChimeOfNight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
