// Generated from the card store by `just card header`: notes go below the end marker.
//! Fist of Suns {3}
//! Artifact
//!
//! You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FistOfSuns
    .abilities(&[Ability::rule_change(&RuleChange::pay_instead(
        Players::You,
        Filter::Any,
        mana("{W}{U}{B}{R}{G}"),
    ))])
    .card();
