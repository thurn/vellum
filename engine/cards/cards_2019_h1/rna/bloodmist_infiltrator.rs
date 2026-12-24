// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodmist Infiltrator {2}{B}
//! Creature — Vampire, 3/1
//!
//! Whenever this creature attacks, you may sacrifice another creature. If you do, this creature
//! can't be blocked this turn.
// End of the generated card header.
// Provisional (unread cfc16736ec8b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodmistInfiltrator
    .abilities(&[whenever_attacks(&sequence(&[
        may(
            you(),
            &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
        ),
        if_then(
            Condition::Did,
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();
