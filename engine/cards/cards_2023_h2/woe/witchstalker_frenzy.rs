// Generated from the card store by `just card header`: notes go below the end marker.
//! Witchstalker Frenzy {3}{R}
//! Instant
//!
//! This spell costs {1} less to cast for each creature that attacked this turn.
//! Witchstalker Frenzy deals 5 damage to target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchstalkerFrenzy
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::Tally(
            Players::EachPlayer,
            Tally::CreaturesAttacked,
            Span::ThisTurn,
        )))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
    ])
    .card();
