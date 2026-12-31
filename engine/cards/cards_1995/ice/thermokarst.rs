// Generated from the card store by `just card header`: notes go below the end marker.
//! Thermokarst {1}{G}{G}
//! Sorcery
//!
//! Destroy target land. If that land was a snow land, you gain 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thermokarst
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&if_else(
            Condition::Is(
                target(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::SNOW),
                ]),
            ),
            &sequence(&[destroy(target()), gain_life(you(), 1)]),
            &destroy(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Land))])])
    .card();
