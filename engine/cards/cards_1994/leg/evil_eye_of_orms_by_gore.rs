// Generated from the card store by `just card header`: notes go below the end marker.
//! Evil Eye of Orms-by-Gore {4}{B}
//! Creature — Eye, 3/6
//!
//! Non-Eye creatures you control can't attack.
//! This creature can't be blocked except by Walls.
// End of the generated card header.
// Provisional (unread 28845b4e5915, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvilEyeOfOrmsByGore
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack {
                attackers: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Eye)),
                    Filter::Whose(&Players::You),
                ])),
                unless_defender_controls: None,
            },
            when: When::Never,
        }),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Wall)),
        )),
    ])
    .card();
