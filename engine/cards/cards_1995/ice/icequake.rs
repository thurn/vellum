// Generated from the card store by `just card header`: notes go below the end marker.
//! Icequake {1}{B}{B}
//! Sorcery
//!
//! Destroy target land. If that land was a snow land, Icequake deals 1 damage to that land's
//! controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Icequake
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
            &sequence(&[
                destroy(target()),
                deal_damage_to(controller_of(target()), 1),
            ]),
            &destroy(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Land)),
        (2, Reference::That(ReferenceNoun::Land)),
    ])])
    .card();
