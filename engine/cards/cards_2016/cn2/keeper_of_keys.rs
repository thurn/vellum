// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of Keys {3}{U}{U}
//! Creature — Human Rogue Mutant, 4/4
//!
//! When this creature enters, you become the monarch.
//! At the beginning of your upkeep, if you're the monarch, creatures you control can't be blocked
//! this turn.
// End of the generated card header.
// Provisional (unread db51666328ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeperOfKeys
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Holds(Players::You, PlayerDesignation::Monarch))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
