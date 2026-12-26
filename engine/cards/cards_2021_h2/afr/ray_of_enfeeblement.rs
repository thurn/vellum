// Generated from the card store by `just card header`: notes go below the end marker.
//! Ray of Enfeeblement {B}
//! Instant
//!
//! Target creature gets -4/-1 until end of turn. If that creature is white, it gets -4/-4 until end
//! of turn instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RayOfEnfeeblement
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(
                target(),
                Filter::Colors(Colors::WHITE),
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-4, -4)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-4, -1)],
                Duration::EndOfTurn,
            ),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
