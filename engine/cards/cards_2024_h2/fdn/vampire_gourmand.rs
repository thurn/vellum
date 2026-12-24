// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Gourmand {1}{B}
//! Creature — Vampire, 2/2
//!
//! Whenever this creature attacks, you may sacrifice another creature. If you do, draw a card and
//! this creature can't be blocked this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireGourmand
    .abilities(&[whenever_attacks(&sequence(&[
        may(
            you(),
            &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
        ),
        if_then(
            Condition::Did,
            &sequence(&[
                draw(you(), 1),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(this()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ]))])
    .card();
