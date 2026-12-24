// Generated from the card store by `just card header`: notes go below the end marker.
//! Paragon of Eternal Wilds {3}{G}
//! Creature — Human Druid, 2/2
//!
//! Other green creatures you control get +1/+1.
//! {G}, {T}: Another target green creature you control gains trample until end of turn. (It can
//! deal excess combat damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread e906ed33c85c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParagonOfEternalWilds
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::GREEN),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Colors(Colors::GREEN),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
