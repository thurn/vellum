// Generated from the card store by `just card header`: notes go below the end marker.
//! Glint Hawk {W}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, sacrifice it unless you return an artifact you control to its owner's
//! hand.
// End of the generated card header.
// Provisional (unread 96ac2df11afd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlintHawk
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            Prompt::new(Purpose::ReturnToHandCost)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
