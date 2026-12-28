// Generated from the card store by `just card header`: notes go below the end marker.
//! Feast of Worms {3}{G}{G}
//! Sorcery — Arcane
//!
//! Destroy target land. If that land was legendary, its controller sacrifices another land of their
//! choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY: Condition = Condition::Is(target(), Filter::Supertypes(Supertypes::LEGENDARY));
const ANOTHER_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Not(&Filter::OneOf(&target())),
]);

pub static CARD: CardDef = Printed::FeastOfWorms
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(Types::LAND)))
        .effect(&if_else(
            LEGENDARY,
            &sequence(&[
                destroy(target()),
                sacrifice_chosen(controller_of(target()), ANOTHER_LAND, 1),
            ]),
            &destroy(target()),
        ))])
    .card();
