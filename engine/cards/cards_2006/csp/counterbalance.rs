// Generated from the card store by `just card header`: notes go below the end marker.
//! Counterbalance {U}{U}
//! Enchantment
//!
//! Whenever an opponent casts a spell, you may reveal the top card of your library. If you do,
//! counter that spell if it has the same mana value as the revealed card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SAME: Condition = Condition::Compare(
    Amount::ManaValue(those()),
    Comparison::Equal,
    Amount::ManaValue(Objects::TriggeredOn),
);

pub static CARD: CardDef = Printed::Counterbalance
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(&sequence(
            &[
                may(you(), &reveal(top_of_library(&Players::You, 1))),
                if_then(if_you_do(), &if_then(SAME, &counter(Objects::TriggeredOn))),
            ],
        )),
    ])
    .card();
