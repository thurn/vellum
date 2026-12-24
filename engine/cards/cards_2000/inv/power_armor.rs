// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Armor {4}
//! Artifact
//!
//! Domain — {3}, {T}: Target creature gets +1/+1 until end of turn for each basic land type among
//! lands you control.
// End of the generated card header.
// Provisional (unread a4d6814b15ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerArmor
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .domain()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Distinct(
                        Quality::BasicLandType,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                    &Amount::Distinct(
                        Quality::BasicLandType,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                )],
                Duration::EndOfTurn,
            ))],
    )
    .card();
