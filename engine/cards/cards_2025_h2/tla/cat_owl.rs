// Generated from the card store by `just card header`: notes go below the end marker.
//! Cat-Owl {3}{W/U}
//! Creature — Cat Bird, 3/3
//!
//! Flying
//! Whenever this creature attacks, untap target artifact or creature.
// End of the generated card header.
// Provisional (unread a6ae107a30ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatOwl
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
