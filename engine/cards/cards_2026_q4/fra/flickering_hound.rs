// Generated from the card store by `just card header`: notes go below the end marker.
//! Flickering Hound {3}{W}
//! Creature — Dog, 2/2
//!
//! Whenever you cast a creature spell, exile up to one other target creature you control, then
//! return that card to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (unread d82906c9fa81, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlickeringHound
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .target(
        &TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        )
        .other(),
    )
    .effect(&sequence(&[
        exile(target()),
        put_onto_battlefield(&onto_battlefield(those())),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();
