// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvia Tilly, Joy of Discovery {2}{G}
//! Legendary Creature — Human Scientist Artificer, 2/2
//!
//! When Sylvia Tilly enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
//! At the beginning of combat on your turn, you may pay {1} and exile a card from your graveyard.
//! When you do, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SylviaTillyJoyOfDiscovery
    .abilities(&[
        when_enters(&surveil(you(), 2)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may_pay_cost(
                    you(),
                    Cost::of(
                        mana("{1}"),
                        &[CostPart::Chosen(
                            CostAction::Exile,
                            Chosen {
                                zone: Zone::Graveyard,
                                filter: Filter::Any,
                                other: false,
                                measure: Measure::Count(1),
                            },
                        )],
                    ),
                ),
                reflexive(Condition::Did, 2),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
