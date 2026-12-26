// Generated from the card store by `just card header`: notes go below the end marker.
//! Duel for Dominance {1}{G}
//! Instant
//!
//! Coven — Choose target creature you control and target creature you don't control. If you control
//! three or more creatures with different powers, put a +1/+1 counter on the chosen creature you
//! control. Then the chosen creatures fight each other. (Each deals damage equal to its power to
//! the other.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuelForDominance
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
        ])
        .effect(&sequence(&[
            if_then(
                Condition::Compare(
                    Amount::Distinct(
                        Quality::Power,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
                &add_counters(target(), CounterKind::PlusOne, 1),
            ),
            fight(target(), nth_target(1)),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Coven")])
    .card();
