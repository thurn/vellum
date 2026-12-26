// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Rake {2}{B}
//! Sorcery
//!
//! Target player discards two cards.
//! Overload {1}{B} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindRake
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 2)),
        Ability::spell().effect(&discard(each_player(), 2)),
    ])
    .casting(&[CastingOption::overload(mana("{1}{B}"), 1)])
    .card();
