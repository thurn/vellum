// Generated from the card store by `just card header`: notes go below the end marker.
//! Glorious End {2}{R}
//! Instant
//!
//! End the turn. (Exile all spells and abilities from the stack, including this card. The player
//! whose turn it is discards down to their maximum hand size. Damage wears off, and "this turn" and
//! "until end of turn" effects end.)
//! At the beginning of your next end step, you lose the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloriousEnd
    .abilities(&[
        Ability::spell().effect(&sequence(&[end_turn(), delay(1)])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&lose_game(you())),
    ])
    .card();
