// Generated from the card store by `just card header`: notes go below the end marker.
//! Rug of Smothering {3}
//! Artifact Creature — Construct, 1/3
//!
//! Flying
//! Whenever a player casts a spell, they lose 1 life for each spell they've cast this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RugOfSmothering
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&const { Trigger::casts(each_player(), Filter::Any) }).effect(
            &Effect::LoseLife {
                player: that_player(),
                amount: Amount::Tally(Players::ThatPlayer, Tally::SpellsCast, Span::ThisTurn),
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
