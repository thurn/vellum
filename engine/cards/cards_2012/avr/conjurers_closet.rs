// Generated from the card store by `just card header`: notes go below the end marker.
//! Conjurer's Closet {5}
//! Artifact
//!
//! At the beginning of your end step, you may exile target creature you control, then return that
//! card to the battlefield under your control.
// End of the generated card header.
// Provisional (unread 8c9707d366ab, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConjurersCloset
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(
                you(),
                &sequence(&[
                    exile(target()),
                    put_onto_battlefield(&onto_battlefield_under(those(), you())),
                ]),
            )),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
