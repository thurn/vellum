// Generated from the card store by `just card header`: notes go below the end marker.
//! Lulu, Loyal Hollyphant {3}{W}
//! Legendary Creature — Elephant Angel, 3/2
//!
//! Flying
//! At the beginning of your end step, if a permanent you controlled left the battlefield this turn,
//! put a +1/+1 counter on each tapped creature you control, then untap them.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each tapped creature you control", which the trigger counts and then untaps.
const TAPPED: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Tapped,
]));

pub static CARD: CardDef = Printed::LuluLoyalHollyphant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                add_counters(TAPPED, CounterKind::PlusOne, 1),
                Effect::Untap(TAPPED),
            ])),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
