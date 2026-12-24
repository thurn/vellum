// Generated from the card store by `just card header`: notes go below the end marker.
//! Mu Yanling {4}{U}{U}
//! Legendary Planeswalker — Yanling, loyalty 5
//!
//! +2: Target creature can't be blocked this turn.
//! −3: Draw two cards.
//! −10: Tap all creatures your opponents control. You take an extra turn after this one.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuYanling
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-3)).effect(&draw(you(), 2)),
        Ability::activated(Cost::loyalty(-10)).effect(&sequence(&[
            Effect::Tap(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            extra_turn(you()),
        ])),
    ])
    .card();
