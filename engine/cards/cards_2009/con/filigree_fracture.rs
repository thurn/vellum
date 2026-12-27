// Generated from the card store by `just card header`: notes go below the end marker.
//! Filigree Fracture {2}{G}
//! Instant
//!
//! Destroy target artifact or enchantment. If that permanent was blue or black, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiligreeFracture
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT.union(Types::ENCHANTMENT),
        )))
        .effect(&if_else(
            Condition::Is(target(), Filter::Colors(Colors::BLUE.union(Colors::BLACK))),
            &sequence(&[destroy(target()), draw(you(), 1)]),
            &destroy(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();
