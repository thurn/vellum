// Generated from the card store by `just card header`: notes go below the end marker.
//! Otter-Penguin {1}{U}
//! Creature — Otter Bird, 2/1
//!
//! Whenever you draw your second card each turn, this creature gets +1/+2 until end of turn and
//! can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OtterPenguin
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 2)], Duration::EndOfTurn),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
