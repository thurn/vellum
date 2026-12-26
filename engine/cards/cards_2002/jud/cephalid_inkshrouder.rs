// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Inkshrouder {2}{U}
//! Creature — Octopus, 2/1
//!
//! Discard a card: This creature gains shroud until end of turn and can't be blocked this turn. (A
//! creature with shroud can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (unread 2b39019bb197, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidInkshrouder
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::SHROUD)],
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
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
