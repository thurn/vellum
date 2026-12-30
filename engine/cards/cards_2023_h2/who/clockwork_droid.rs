// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Droid {2}
//! Artifact Creature — Robot, 3/1
//!
//! You may exert this creature as it attacks. When you do, it can't be blocked this turn and you
//! scry 1. (An exerted creature won't untap during your next untap step. To scry 1, look at the top
//! card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClockworkDroid
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ])),
    ])
    .wordings(&[
        Wording::of(0)
            .says_you()
            .joined(&[Join::Stop, Join::And])
            .refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(1).says_you().joined(&[Join::Stop, Join::And]),
    ])
    .card();
