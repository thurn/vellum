// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon's Glory {W}
//! Instant
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Target creature gets +2/+2 until end of turn. If this spell was bargained, that creature also
//! gains flying and lifelink until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchonsGlory
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Paid(CastingKind::Bargain),
                &modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::FLYING.union(Keywords::LIFELINK),
                    )],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .casting(&[CastingOption::Bargain])
    .card();
