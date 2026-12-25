// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistcutter Hydra {X}{G}
//! Creature — Hydra, 0/0
//!
//! This spell can't be countered.
//! Haste, protection from blue
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 84272e914aa8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistcutterHydra
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLUE,
            ))],
        }),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
    ])
    .card();
