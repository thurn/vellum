// Generated from the card store by `just card header`: notes go below the end marker.
//! Shell Shield {U}
//! Instant
//!
//! Kicker {1} (You may pay an additional {1} as you cast this spell.)
//! Target creature you control gets +0/+3 until end of turn. If this spell was kicked, that
//! creature also gains hexproof until end of turn. (It can't be the target of spells or abilities
//! your opponents control.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShellShield
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(0, 3)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HEXPROOF)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
