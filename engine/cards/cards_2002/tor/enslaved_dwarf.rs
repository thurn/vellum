// Generated from the card store by `just card header`: notes go below the end marker.
//! Enslaved Dwarf {R}
//! Creature — Dwarf, 1/1
//!
//! {R}, Sacrifice this creature: Target black creature gets +1/+0 and gains first strike until end
//! of turn.
// End of the generated card header.
// Provisional (unread eb0a4b2b2c35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnslavedDwarf
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::BLACK),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
