// Generated from the card store by `just card header`: notes go below the end marker.
//! Restoration Angel {3}{W}
//! Creature — Angel, 3/4
//!
//! Flash
//! Flying
//! When this creature enters, you may exile target non-Angel creature you control, then return that
//! card to the battlefield under your control.
// End of the generated card header.
// Provisional (unread 65556907a6cd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestorationAngel
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Angel)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&may(
            you(),
            &sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
            ]),
        ))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
