// Generated from the card store by `just card header`: notes go below the end marker.
//! Wake of Destruction {3}{R}{R}{R}
//! Sorcery
//!
//! Destroy target land and all other lands with the same name as that land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakeOfDestruction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(Objects::And(
            &target(),
            &Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::SameNameAs(&target()),
            ]))),
        )))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Land))])])
    .card();
