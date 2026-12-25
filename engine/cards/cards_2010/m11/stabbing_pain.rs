// Generated from the card store by `just card header`: notes go below the end marker.
//! Stabbing Pain {B}
//! Instant
//!
//! Target creature gets -1/-1 until end of turn. Tap that creature.
// End of the generated card header.
// Provisional (unread f2cbc5f4eca1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StabbingPain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(target()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
