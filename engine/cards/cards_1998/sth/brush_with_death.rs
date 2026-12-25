// Generated from the card store by `just card header`: notes go below the end marker.
//! Brush with Death {2}{B}
//! Sorcery
//!
//! Buyback {2}{B}{B} (You may pay an additional {2}{B}{B} as you cast this spell. If you do, put
//! this card into your hand as it resolves.)
//! Target opponent loses 2 life. You gain 2 life.
// End of the generated card header.
// Provisional (unread 451bdc5bafd6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrushWithDeath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .casting(&[CastingOption::Buyback(mana("{2}{B}{B}"))])
    .card();
