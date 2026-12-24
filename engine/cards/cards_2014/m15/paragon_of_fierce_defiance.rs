// Generated from the card store by `just card header`: notes go below the end marker.
//! Paragon of Fierce Defiance {3}{R}
//! Creature — Human Warrior, 2/2
//!
//! Other red creatures you control get +1/+1.
//! {R}, {T}: Another target red creature you control gains haste until end of turn. (It can attack
//! and {T} this turn.)
// End of the generated card header.
// Provisional (unread 3e911764245e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParagonOfFierceDefiance
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::RED),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Colors(Colors::RED),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
