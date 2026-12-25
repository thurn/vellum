// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstable Shapeshifter {3}{U}
//! Creature — Shapeshifter, 0/1
//!
//! Whenever another creature enters, this creature becomes a copy of that creature, except it has
//! this ability.
// End of the generated card header.
// Provisional (unread 78775499b44a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnstableShapeshifter
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&become_copy_except(
        this(),
        Objects::TriggeredOn,
        ExceptIx::new(0),
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&become_copy_except(
        this(),
        Objects::TriggeredOn,
        ExceptIx::new(0),
    ))])
    .card();
