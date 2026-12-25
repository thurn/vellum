// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Cave-Diver {2}{U}
//! Creature — Merfolk Scout, 2/4
//!
//! Whenever a creature you control explores, this creature gets +1/+0 until end of turn and can't
//! be blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkCaveDiver
    .abilities(&[
        Ability::triggered(&Trigger::explores(vellum_card::Subject::A(
            creature_you_control(),
        )))
        .effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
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
