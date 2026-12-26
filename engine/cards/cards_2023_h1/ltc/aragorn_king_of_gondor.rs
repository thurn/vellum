// Generated from the card store by `just card header`: notes go below the end marker.
//! Aragorn, King of Gondor {1}{U}{R}{W}
//! Legendary Creature — Human Noble, 4/4
//!
//! Vigilance, lifelink
//! When Aragorn enters, you become the monarch.
//! Whenever Aragorn attacks, up to one target creature can't block this turn. If you're the
//! monarch, creatures can't block this turn.
// End of the generated card header.
// Provisional (unread 386d90665271, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AragornKingOfGondor
    .keywords(Keywords::LIFELINK.union(Keywords::VIGILANCE))
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Holds(Players::You, PlayerDesignation::Monarch),
                    &change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::Block(permanents(Filter::Types(Types::CREATURE))),
                            when: When::Never,
                        },
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
