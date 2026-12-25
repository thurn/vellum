// Generated from the card store by `just card header`: notes go below the end marker.
//! Vectis Agents {3}{U}{B}
//! Artifact Creature — Human Rogue, 4/3
//!
//! {U}{B}: This creature gets -2/-0 until end of turn and can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 9b841b9a1987, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VectisAgents
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}{B}"))).effect(&sequence(&[
            modify(
                this(),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            ),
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
