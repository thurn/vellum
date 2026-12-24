// Generated from the card store by `just card header`: notes go below the end marker.
//! Chained Brute {1}{R}
//! Creature — Devil, 4/3
//!
//! This creature doesn't untap during your untap step.
//! {1}, Sacrifice another creature: Untap this creature. Activate only during your turn.
// End of the generated card header.
// Provisional (unread 755310049609, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainedBrute
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .during_your_turn()
        .effect(&Effect::Untap(this())),
    ])
    .card();
