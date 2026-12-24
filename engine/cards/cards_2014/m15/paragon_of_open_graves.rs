// Generated from the card store by `just card header`: notes go below the end marker.
//! Paragon of Open Graves {3}{B}
//! Creature — Skeleton Warrior, 2/2
//!
//! Other black creatures you control get +1/+1.
//! {2}{B}, {T}: Another target black creature you control gains deathtouch until end of turn. (Any
//! amount of damage it deals to a creature is enough to destroy it.)
// End of the generated card header.
// Provisional (unread 3704473e9ecb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParagonOfOpenGraves
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLACK),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Colors(Colors::BLACK),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
