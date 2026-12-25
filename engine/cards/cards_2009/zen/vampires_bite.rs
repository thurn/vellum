// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire's Bite {B}
//! Instant
//!
//! Kicker {2}{B} (You may pay an additional {2}{B} as you cast this spell.)
//! Target creature gets +3/+0 until end of turn. If this spell was kicked, that creature gains
//! lifelink until end of turn. (Damage dealt by the creature also causes its controller to gain
//! that much life.)
// End of the generated card header.
// Provisional (unread 099c1024379c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampiresBite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 0)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::LIFELINK)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
