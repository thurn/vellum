// Generated from the card store by `just card header`: notes go below the end marker.
//! Turf Wound {2}{R}
//! Instant
//!
//! Target player can't play lands this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurfWound
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: target_player(),
                    what: Governed::PlayLands,
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
