// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow of Mortality {13}{B}{B}
//! Creature — Avatar, 7/7
//!
//! If your life total is less than your starting life total, this spell costs {X} less to cast,
//! where X is the difference.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LIFE_BELOW_START: Amount = Amount::Difference(
    &Amount::StartingLife(Players::You),
    &Amount::Life(Players::You),
);

const LIFE_IS_BELOW_START: Condition = Condition::Compare(
    Amount::Life(Players::You),
    Comparison::LessThan,
    Amount::StartingLife(Players::You),
);

pub static CARD: CardDef = Printed::ShadowOfMortality
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&LIFE_BELOW_START))
            .only_if(&LIFE_IS_BELOW_START)
            .on_the_stack(),
    ])
    .card();
