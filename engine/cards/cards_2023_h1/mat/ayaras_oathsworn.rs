// Generated from the card store by `just card header`: notes go below the end marker.
//! Ayara's Oathsworn {1}{B}
//! Creature — Human Knight, 2/2
//!
//! Menace
//! Whenever this creature deals combat damage to a player, if it has fewer than four +1/+1 counters
//! on it, put a +1/+1 counter on it. Then if it has exactly four +1/+1 counters on it, search your
//! library for a card, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const P1P1: Amount = Amount::Counters(Objects::This, CounterKind::PlusOne);

pub static CARD: CardDef = Printed::AyarasOathsworn
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&Condition::Compare(
                P1P1,
                Comparison::LessThan,
                Amount::Fixed(4),
            ))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                if_then(
                    Condition::Compare(P1P1, Comparison::Equal, Amount::Fixed(4)),
                    &search(you(), Filter::Any, Found::ToHand),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
