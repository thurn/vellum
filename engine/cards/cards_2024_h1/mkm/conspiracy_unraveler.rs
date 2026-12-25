// Generated from the card store by `just card header`: notes go below the end marker.
//! Conspiracy Unraveler {5}{U}{U}
//! Creature — Sphinx Detective, 6/6
//!
//! Flying
//! You may collect evidence 10 rather than pay the mana cost for spells you cast. (To collect
//! evidence 10, exile cards with total mana value 10 or greater from your graveyard.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FOR_EVIDENCE: RuleChange = RuleChange::cast_for_evidence(Players::You, Filter::Any, 10);

pub static CARD: CardDef = Printed::ConspiracyUnraveler
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&FOR_EVIDENCE)])
    .card();
