// Generated from the card store by `just card header`: notes go below the end marker.
//! Siege of Towers {1}{R}
//! Sorcery
//!
//! Replicate {1}{R} (When you cast this spell, copy it for each time you paid its replicate cost.
//! You may choose new targets for the copies.)
//! Target Mountain becomes a 3/1 creature. It's still a land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SiegeOfTowers
    .casting(&[CastingOption::Replicate {
        cost: mana("{1}{R}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Mountain),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(1)),
                    Modification::AddTypes(Types::CREATURE),
                ],
                Duration::Indefinite,
            )),
    ])
    .card();
