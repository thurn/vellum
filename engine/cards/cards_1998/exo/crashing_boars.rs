// Generated from the card store by `just card header`: notes go below the end marker.
//! Crashing Boars {3}{G}{G}
//! Creature — Boar, 4/4
//!
//! Whenever this creature attacks, defending player chooses an untapped creature they control. That
//! creature blocks this creature this turn if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An untapped creature they control".
const THEIR_UNTAPPED: Filter = Filter::All(&[
    creature(),
    Filter::Not(&Filter::Tapped),
    Filter::Whose(&Players::DefendingPlayer),
]);

pub static CARD: CardDef = Printed::CrashingBoars
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        choose(
            defending_player(),
            permanents(THEIR_UNTAPPED),
            Prompt::new(Purpose::Choose).most(1),
        ),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlocksIfAble {
                    blockers: those(),
                    attackers: this(),
                },
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
