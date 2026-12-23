// Generated from the card store by `just card header`: notes go below the end marker.
//! Noctis, Prince of Lucis {1}{W}{U}{B}
//! Legendary Creature — Human Noble, 4/3
//!
//! Lifelink
//! You may cast artifact spells from your graveyard by paying 3 life in addition to paying their
//! other costs. If you cast a spell this way, that artifact enters with a finality counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoctisPrinceOfLucis
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastFromGraveyard {
            spells: Filter::Types(Types::ARTIFACT),
            parts: &[CostPart::Life(3)],
            enters_with: Some(CounterKind::Finality),
        },
        when: When::AsUsual,
    })])
    .card();
