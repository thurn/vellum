// Generated from the card store by `just card header`: notes go below the end marker.
//! Yip Yip! {W}
//! Instant — Lesson
//!
//! Target creature you control gets +2/+2 until end of turn. If that creature is an Ally, it also
//! gains flying until end of turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YipYip
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(target(), Filter::Subtype(Subtype::Ally)),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
