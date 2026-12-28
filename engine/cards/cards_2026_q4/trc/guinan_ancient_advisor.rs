// Generated from the card store by `just card header`: notes go below the end marker.
//! Guinan, Ancient Advisor {2}{W}
//! Legendary Creature — El-Aurian Advisor, 1/4
//!
//! {1}, {T}: Put a +1/+1 counter on each creature you control that entered this turn. If you put
//! two or more +1/+1 counters on creatures this way, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuinanAncientAdvisor
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::EnteredThisTurn,
                ])),
                CounterKind::PlusOne,
                1,
            ),
            if_then(
                Condition::Compare(Amount::ThatMany, Comparison::AtLeast, Amount::Fixed(2)),
                &draw(you(), 1),
            ),
        ])),
    ])
    .card();
