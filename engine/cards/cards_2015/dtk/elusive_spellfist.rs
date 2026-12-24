// Generated from the card store by `just card header`: notes go below the end marker.
//! Elusive Spellfist {1}{U}
//! Creature — Human Monk, 1/3
//!
//! Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn and can't be
//! blocked this turn.
// End of the generated card header.
// Provisional (unread 64351e03d3d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElusiveSpellfist
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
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
