// Generated from the card store by `just card header`: notes go below the end marker.
//! Fighting Chance {R}
//! Instant
//!
//! For each blocking creature, flip a coin. If you win the flip, prevent all combat damage that
//! would be dealt by that creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FightingChance
    .abilities(&[Ability::spell().effect(&Effect::ForEachObject {
        objects: permanents(Filter::All(&[creature(), Filter::Blocking])),
        effect: &sequence(&[
            flip_coin(you()),
            if_then(
                if_you_win_the_flip(),
                &prevent_all_combat_damage(Objects::Each, PreventSide::By),
            ),
        ]),
    })])
    .card();
