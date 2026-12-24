// Generated from the card store by `just card header`: notes go below the end marker.
//! Paragon of Gathering Mists {3}{U}
//! Creature — Human Wizard, 2/2
//!
//! Other blue creatures you control get +1/+1.
//! {U}, {T}: Another target blue creature you control gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 5e1388e27593, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParagonOfGatheringMists
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLUE),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Colors(Colors::BLUE),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
