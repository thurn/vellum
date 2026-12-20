// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolarian Geyser {2}{U}
//! Sorcery
//!
//! Kicker {W} (You may pay an additional {W} as you cast this spell.)
//! Return target creature to its owner's hand. Draw a card. If this spell was kicked, you gain 3
//! life.
// End of the generated card header.
// Phase draft 4cb6ef5f1d65: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TolarianGeyser
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            draw(you(), 1),
            if_then(Condition::Paid(CastingKind::Kicker), &gain_life(you(), 3)),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
