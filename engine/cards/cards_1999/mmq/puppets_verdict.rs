// Generated from the card store by `just card header`: notes go below the end marker.
//! Puppet's Verdict {1}{R}{R}
//! Instant
//!
//! Flip a coin. If you win the flip, destroy all creatures with power 2 or less. If you lose the
//! flip, destroy all creatures with power 3 or greater.
// End of the generated card header.
// Provisional (unread 442aa7ca588e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PuppetsVerdict
    .abilities(&[Ability::spell().effect(&sequence(&[
        flip_coin(you()),
        if_then(
            if_you_win_the_flip(),
            &destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                power_at_most(2),
            ]))),
        ),
        if_then(
            if_you_lose_the_flip(),
            &destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                power_at_least(3),
            ]))),
        ),
    ]))])
    .card();
