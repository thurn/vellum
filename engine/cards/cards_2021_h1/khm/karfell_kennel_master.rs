// Generated from the card store by `just card header`: notes go below the end marker.
//! Karfell Kennel-Master {4}{B}
//! Creature — Zombie Berserker, 4/4
//!
//! When this creature enters, up to two target creatures each get +1/+0 and gain indestructible
//! until end of turn. (Damage and effects that say "destroy" don't destroy them.)
// End of the generated card header.
// Provisional (unread 21dba6afe9e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarfellKennelMaster
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
