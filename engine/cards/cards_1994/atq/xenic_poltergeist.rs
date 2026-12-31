// Generated from the card store by `just card header`: notes go below the end marker.
//! Xenic Poltergeist {1}{B}{B}
//! Creature — Spirit, 1/1
//!
//! {T}: Until your next upkeep, target noncreature artifact becomes an artifact creature with power
//! and toughness each equal to its mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XenicPoltergeist
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::ManaValue(target()), &Amount::ManaValue(target())),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            ],
            Duration::UntilYourNextUpkeep,
        ))])
    .card();
