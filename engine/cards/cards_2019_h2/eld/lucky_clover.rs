// Generated from the card store by `just card header`: notes go below the end marker.
//! Lucky Clover {2}
//! Artifact
//!
//! Whenever you cast an Adventure instant or sorcery spell, copy it. You may choose new targets for
//! the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ADVENTURE_SPELL: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Types(Types::INSTANT),
        Filter::Types(Types::SORCERY),
    ]),
    Filter::Subtype(Subtype::Adventure),
]);

pub static CARD: CardDef = Printed::LuckyClover
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::You, ADVENTURE_SPELL) },
    )
    .effect(&copy_spell(Objects::TriggeredOn))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
