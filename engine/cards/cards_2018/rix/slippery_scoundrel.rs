// Generated from the card store by `just card header`: notes go below the end marker.
//! Slippery Scoundrel {2}{U}
//! Creature — Human Pirate, 2/2
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! As long as you have the city's blessing, this creature has hexproof and can't be blocked.
// End of the generated card header.
// Provisional (unread a567c9e49490, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlipperyScoundrel
    .keywords(Keywords::ASCEND)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Holds(
                Players::You,
                PlayerDesignation::CitysBlessing,
            )),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Holds(
            Players::You,
            PlayerDesignation::CitysBlessing,
        ))
        .in_paragraph_before(),
    ])
    .card();
