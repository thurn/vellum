// Generated from the card store by `just card header`: notes go below the end marker.
//! Grassland Crusader {5}{W}
//! Creature — Human Cleric Soldier, 2/4
//!
//! {T}: Target Elf or Soldier creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 061d66c79f95, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrasslandCrusader
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Elf),
                ]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Soldier),
                ]),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
