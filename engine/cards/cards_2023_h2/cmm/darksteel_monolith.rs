// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Monolith {8}
//! Artifact
//!
//! Indestructible
//! Once each turn, you may pay {0} rather than pay the mana cost for a colorless spell you cast
//! from your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelMonolith
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[Ability::rule_change(&RuleChange::pay_instead_once_each_turn(
        Filter::Colorless,
        Zone::Hand,
        mana("{0}"),
    ))])
    .card();
