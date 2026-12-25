// Generated from the card store by `just card header`: notes go below the end marker.
//! Aggressive Sabotage {2}{B}
//! Sorcery
//!
//! Kicker {R} (You may pay an additional {R} as you cast this spell.)
//! Target player discards two cards. If this spell was kicked, it deals 3 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AggressiveSabotage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard(target_player(), 2),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &deal_damage_to(target_player(), 3),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
