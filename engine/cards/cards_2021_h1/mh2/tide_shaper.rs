// Generated from the card store by `just card header`: notes go below the end marker.
//! Tide Shaper {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! Kicker {1} (You may pay an additional {1} as you cast this spell.)
//! When this creature enters, if it was kicked, target land becomes an Island for as long as this
//! creature remains on the battlefield.
//! This creature gets +1/+1 as long as an opponent controls an Island.
// End of the generated card header.
// Provisional (unread 8d254b69f597, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TideShaper
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&modify(
                target(),
                &[Modification::SetLandTypes(BasicLandTypes::ISLAND)],
                Duration::WhileSource(SourceBound::REMAINS),
            )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Island),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
