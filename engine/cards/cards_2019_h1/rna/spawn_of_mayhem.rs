// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawn of Mayhem {2}{B}{B}
//! Creature — Demon, 4/4
//!
//! Spectacle {1}{B}{B} (You may cast this spell for its spectacle cost rather than its mana cost if
//! an opponent lost life this turn.)
//! Flying, trample
//! At the beginning of your upkeep, this creature deals 1 damage to each player. Then if you have
//! 10 or less life, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread e754ea3a8de0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpawnOfMayhem
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .joined(&[vellum_card::Join::StopThen])
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Players(each_player()),
                    amount: Amount::Fixed(1),
                },
                if_then(
                    Condition::Compare(
                        Amount::Life(Players::You),
                        Comparison::AtMost,
                        Amount::Fixed(10),
                    ),
                    &add_counters(this(), CounterKind::PlusOne, 1),
                ),
            ])),
    ])
    .casting(&[CastingOption::keyed(
        CostKeyword::Spectacle,
        mana("{1}{B}{B}"),
    )])
    .card();
