// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironheart, Clever Champion {4}{U}
//! Legendary Artifact Creature — Human Hero, 3/4
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Flying
//! Noncreature spells you cast have improvise.
// End of the generated card header.
// Provisional (unread 366f03260b52, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronheartCleverChampion
    .keywords(Keywords::FLYING.union(Keywords::IMPROVISE))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::GrantPayment {
            spells: Filter::Not(&Filter::Types(Types::CREATURE)),
            keyword: Keywords::IMPROVISE,
        },
        when: When::AsUsual,
    })])
    .card();
