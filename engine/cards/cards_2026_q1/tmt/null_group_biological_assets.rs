// Generated from the card store by `just card header`: notes go below the end marker.
//! Null Group Biological Assets {2}{R}
//! Creature — Mutant Mercenary, 3/1
//!
//! During your turn, this creature has first strike.
//! Whenever this creature attacks, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread b0f2cfedffd1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NullGroupBiologicalAssets
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        whenever_attacks(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .card();
