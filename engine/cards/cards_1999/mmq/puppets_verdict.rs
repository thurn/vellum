// Generated from the card store by `just card header`: notes go below the end marker.
//! Puppet's Verdict {1}{R}{R}
//! Instant
//!
//! Flip a coin. If you win the flip, destroy all creatures with power 2 or less. If you lose the
//! flip, destroy all creatures with power 3 or greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PuppetsVerdict
    .abilities(&[Ability::spell().effect(&sequence(&[
        flip_coin(you()),
        if_else(
            if_you_win_the_flip(),
            &destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                power_at_most(2),
            ]))),
            &destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                power_at_least(3),
            ]))),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A won flip with no creature of power 2 or less destroys nothing")
                .seed(0)
                .hand(P0, &[Card::PuppetsVerdict])
                .battlefield(P0, &[Card::Mountain; 3])
                .battlefield(P1, &[Card::CrawWurm])
                .actions(&[
                    ME.casts(Card::PuppetsVerdict),
                    Resolve,
                    THEM.has(Zone::Battlefield, Card::CrawWurm, 1),
                ]),
        ];
}
