// Generated from the card store by `just card header`: notes go below the end marker.
//! Karn's Touch {U}{U}
//! Instant
//!
//! Target noncreature artifact becomes an artifact creature with power and toughness each equal to
//! its mana value until end of turn. (It retains its abilities.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarnsTouch
    .abilities(&[Ability::spell()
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
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
