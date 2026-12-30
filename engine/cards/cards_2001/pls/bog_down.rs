// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Down {2}{B}
//! Sorcery
//!
//! Kicker—Sacrifice two lands. (You may sacrifice two lands in addition to any other costs as you
//! cast this spell.)
//! Target player discards two cards. If this spell was kicked, that player discards three cards
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogDown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &discard(target_player(), 3),
            &discard(target_player(), 2),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::sacrifice_n(Filter::Types(Types::LAND), 2)],
    }])
    .card();
