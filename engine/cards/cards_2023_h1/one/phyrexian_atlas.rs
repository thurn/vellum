// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Atlas {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! Corrupted — Whenever this artifact becomes tapped, each opponent who has three or more poison
//! counters loses 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianAtlas
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&Effect::ForEachPlayer {
            players: Players::EachOpponent,
            starting_with_you: false,
            effect: &if_then(
                Condition::Compare(
                    Amount::PlayerCounters(Players::ThatPlayer, CounterKind::Poison),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
                &lose_life(that_player(), 1),
            ),
        }),
    ])
    .card();
