// Generated from the card store by `just card header`: notes go below the end marker.
//! Rogue Skycaptain {2}{R}
//! Creature — Human Rogue Mercenary, 3/4
//!
//! Flying
//! At the beginning of your upkeep, put a wage counter on this creature. You may pay {2} for each
//! wage counter on it. If you don't, remove all wage counters from this creature and an opponent
//! gains control of it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "{2} for each wage counter on it".
static WAGES: Amount = Amount::Times(2, &Amount::Counters(Objects::This, CounterKind::Wage));

pub static CARD: CardDef = Printed::RogueSkycaptain
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Wage, 1),
            may_pay_cost(you(), Cost::part(&CostPart::GenericFor(&WAGES))),
            if_then(
                Condition::Not(&Condition::Did),
                &sequence(&[
                    remove_all_counters_of_kind_from_this(CounterKind::Wage),
                    choose_value(you(), ChosenKind::Opponent),
                    modify(
                        this(),
                        &[Modification::ControlBy(&Players::Chosen)],
                        Duration::Indefinite,
                    ),
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
