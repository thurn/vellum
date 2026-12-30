// Generated from the card store by `just card header`: notes go below the end marker.
//! Cresting Mosasaurus {6}{U}{U}
//! Creature — Dinosaur, 4/8
//!
//! Emerge {6}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! When this creature enters, if you cast it, return each non-Dinosaur creature to its owner's
//! hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrestingMosasaurus
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Cast(Objects::This))
        .effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Dinosaur)),
        ]))))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .casting(&[CastingOption::emerge(
        mana("{6}{U}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card();
