// Generated from the card store by `just card header`: notes go below the end marker.
//! Daily Bugle Reporters {3}{W}
//! Creature — Human Citizen, 2/3
//!
//! When this creature enters, choose one —
//! • Puff Piece — Put a +1/+1 counter on each of up to two target creatures.
//! • Investigative Journalism — Return target creature card with mana value 2 or less from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DailyBugleReporters
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 1),
                &[TargetSpec::creature().range(0, 2)],
            )
            .costed(ManaCost::NONE, Some("Puff Piece")),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::graveyard_card(Filter::All(&[
                    creature(),
                    mana_value_at_most(2),
                    yours(),
                ]))],
            )
            .costed(ManaCost::NONE, Some("Investigative Journalism")),
        ])),
    ])
    .card();
