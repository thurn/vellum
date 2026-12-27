// Generated from the card store by `just card header`: notes go below the end marker.
//! Displace {2}{U}
//! Instant
//!
//! Exile up to two target creatures you control, then return those cards to the battlefield under
//! their owner's control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Displace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            creature_you_control(),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
