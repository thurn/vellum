// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Man, Bleeding Edge {3}{U}{U}
//! Legendary Artifact Creature — Human Hero, 3/5
//!
//! Flying
//! Whenever you cast an artifact spell, you may copy it, except the copy isn't legendary. Do this
//! only once each turn. (The copy becomes a token.)
// End of the generated card header.
// Provisional (unread 4ed44e49c072, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronManBleedingEdge
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .do_only_once_each_turn()
    .effect(&may(
        you(),
        &copy_spell_except_keeping_targets(Objects::TriggeredOn, ExceptIx::new(0)),
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();
