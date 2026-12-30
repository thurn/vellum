// Generated from the card store by `just card header`: notes go below the end marker.
//! Licia, Sanguine Tribune {5}{R}{W}{B}
//! Legendary Creature — Vampire Soldier, 4/4
//!
//! This spell costs {1} less to cast for each 1 life you gained this turn.
//! First strike, lifelink
//! Pay 5 life: Put three +1/+1 counters on Licia. Activate only during your turn and only once each
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiciaSanguineTribune
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::Tally(
            Players::You,
            Tally::LifeGained,
            Span::ThisTurn,
        )))
        .on_the_stack(),
        Ability::activated(Cost::of_parts(&[CostPart::Life(5)]))
            .only_if(&Condition::TurnOf(Players::You))
            .once_each_turn()
            .effect(&add_counters(this(), CounterKind::PlusOne, 3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICIA: &str = Card::LiciaSanguineTribune;
    const BLESSING: &str = Card::ChaplainsBlessing;

    pub const SCENARIOS: &[Scenario] = &[
        // Ten life gained leaves {R}{W}{B}, which the reduction can't touch.
        Scenario::new("life gained this turn reduces the generic mana only")
            .interaction(&[BLESSING])
            .hand(P0, &[LICIA, BLESSING, BLESSING])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(BLESSING),
                Resolve,
                ME.casts(BLESSING),
                Resolve,
                ME.casts(LICIA),
                Resolve,
                ME.controls(LICIA, 1),
                ME.life(30),
            ]),
    ];
}
