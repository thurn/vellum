// Generated from the card store by `just card header`: notes go below the end marker.
//! Jodah, Archmage Eternal {1}{U}{R}{W}
//! Legendary Creature — Human Wizard, 4/3
//!
//! Flying
//! You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JodahArchmageEternal
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::pay_instead(
        Players::You,
        Filter::Any,
        mana("{W}{U}{B}{R}{G}"),
    ))])
    .card();
