// Generated from the card store by `just card header`: notes go below the end marker.
//! Progenitor Mimic {4}{G}{U}
//! Creature — Shapeshifter, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except it has "At
//! the beginning of your upkeep, if this creature isn't a token, create a token that's a copy of
//! this creature."
// End of the generated card header.
// Provisional (unread 0fcc555a72e9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProgenitorMimic
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::CREATURE),
        Some(ExceptIx::new(0)),
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::Name),
    ])])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Not(&Condition::Is(this(), Filter::Token)))
            .effect(&create_copy(you(), this())),
    ])
    .card();
