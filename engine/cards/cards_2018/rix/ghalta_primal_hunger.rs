// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghalta, Primal Hunger {10}{G}{G}
//! Legendary Creature — Elder Dinosaur, 12/12
//!
//! This spell costs {X} less to cast, where X is the total power of creatures you control.
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhaltaPrimalHunger
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::Power(
            permanents(Filter::All(&[creature(), yours()])),
        )))
        .on_the_stack(),
    ])
    .card();
