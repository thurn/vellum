// Generated from the card store by `just card header`: notes go below the end marker.
//! Leap of Faith {2}{W}
//! Instant
//!
//! Target creature gains flying until end of turn. Prevent all damage that would be dealt to that
//! creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeapOfFaith
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
            prevent_all_damage(target()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
