// Generated from the card store by `just card header`: notes go below the end marker.
//! Test of Conviction {1}{W}
//! Sorcery
//!
//! Choose one —
//! • Battle Stations — Put a +1/+1 counter on each creature you control.
//! • Begin Negotiations — Target opponent draws a card. You draw two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TestOfConviction
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
            &[],
        )
        .costed(ManaCost::NONE, Some("Battle Stations")),
        Mode::new(
            &sequence(&[draw(target_player(), 1), draw(you(), 2)]),
            &[TargetSpec::opponent()],
        )
        .costed(ManaCost::NONE, Some("Begin Negotiations")),
    ]))])
    .card();
