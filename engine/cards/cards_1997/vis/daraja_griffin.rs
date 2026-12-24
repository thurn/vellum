// Generated from the card store by `just card header`: notes go below the end marker.
//! Daraja Griffin {3}{W}
//! Creature — Griffin, 2/2
//!
//! Flying
//! Sacrifice this creature: Destroy target black creature.
// End of the generated card header.
// Provisional (unread 668d45b434f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarajaGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
