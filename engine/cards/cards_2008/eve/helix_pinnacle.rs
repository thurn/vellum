// Generated from the card store by `just card header`: notes go below the end marker.
//! Helix Pinnacle {G}
//! Enchantment
//!
//! Shroud (This enchantment can't be the target of spells or abilities.)
//! {X}: Put X tower counters on this enchantment.
//! At the beginning of your upkeep, if there are 100 or more tower counters on this enchantment,
//! you win the game.
// End of the generated card header.
// Provisional (unread e4a7f4e32bbd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HelixPinnacle
    .keywords(Keywords::SHROUD)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{X}"))).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::Tower,
            count: Amount::X,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Tower),
                Comparison::AtLeast,
                Amount::Fixed(100),
            ))
            .effect(&win_game(you())),
    ])
    .card();
