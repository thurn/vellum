// Generated from the card store by `just card header`: notes go below the end marker.
//! Feed the Infection {3}{B}
//! Sorcery
//!
//! You draw three cards and you lose 3 life.
//! Corrupted — Each opponent who has three or more poison counters loses 3 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeedTheInfection
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        lose_life(you(), 3),
        for_each_player(
            each_opponent(),
            &if_then(
                Condition::Compare(
                    Amount::PlayerCounters(Players::ThatPlayer, CounterKind::Poison),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
                &lose_life(that_player(), 3),
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
