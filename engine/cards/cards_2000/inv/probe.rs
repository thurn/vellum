// Generated from the card store by `just card header`: notes go below the end marker.
//! Probe {2}{U}
//! Sorcery
//!
//! Kicker {1}{B} (You may pay an additional {1}{B} as you cast this spell.)
//! Draw three cards, then discard two cards. If this spell was kicked, target player discards two
//! cards.
// End of the generated card header.
// Phase draft 285997e4ae69: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Probe
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(you(), 3),
            discard(you(), 2),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &discard(target_player(), 2),
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
