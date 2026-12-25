// Generated from the card store by `just card header`: notes go below the end marker.
//! Felidar Guardian {3}{W}
//! Creature — Cat Beast, 1/4
//!
//! When this creature enters, you may exile another target permanent you control, then return that
//! card to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (unread 869522ed22ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FelidarGuardian
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Whose(&Players::You)).other())
        .effect(&may(
            you(),
            &sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ))])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
