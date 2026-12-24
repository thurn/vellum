// Generated from the card store by `just card header`: notes go below the end marker.
//! Balthor the Stout {1}{R}{R}
//! Legendary Creature — Dwarf Barbarian, 2/2
//!
//! Other Barbarian creatures get +1/+1.
//! {R}: Another target Barbarian creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 8cb8ceca7309, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalthorTheStout
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Barbarian),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{R}")))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Barbarian),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
