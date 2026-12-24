// Generated from the card store by `just card header`: notes go below the end marker.
//! Paragon of New Dawns {3}{W}
//! Creature — Human Soldier, 2/2
//!
//! Other white creatures you control get +1/+1.
//! {W}, {T}: Another target white creature you control gains vigilance until end of turn.
//! (Attacking doesn't cause it to tap.)
// End of the generated card header.
// Provisional (unread 6ebe568016f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParagonOfNewDawns
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::WHITE),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Colors(Colors::WHITE),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
