// Generated from the card store by `just card header`: notes go below the end marker.
//! Angry Rabble {1}{R}
//! Creature — Human Citizen, 2/2
//!
//! Trample
//! Whenever you cast a spell with mana value 4 or greater, this creature deals 1 damage to each
//! opponent.
//! {5}{R}: Put two +1/+1 counters on this creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngryRabble
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, mana_value_at_least(4)))
            .effect(&deal_damage_to(each_opponent(), 1)),
        Ability::activated(Cost::mana(mana("{5}{R}")))
            .as_a_sorcery()
            .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RABBLE: &str = Card::AngryRabble;
    const ACTIVATION_LANDS: &[&str] = &[
        RABBLE,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A spell with mana value four triggers Angry Rabble")
            .battlefield(
                P0,
                &[
                    RABBLE,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Prop::Planeswalker])
            .actions(&[
                ME.casts(Prop::Planeswalker),
                stack(2),
                Resolve,
                ME.life(20),
                THEM.life(19),
                Resolve,
                ME.controls(Prop::Planeswalker, 1),
            ]),
        Scenario::new("A spell with mana value three does not trigger Angry Rabble")
            .battlefield(P0, &[RABBLE, Card::Plains, Card::Plains, Card::Plains])
            .hand(P0, &[Prop::Flier])
            .actions(&[ME.casts(Prop::Flier), stack(1), Resolve, THEM.life(20)]),
        Scenario::new("Angry Rabble counts the chosen X of a spell on the stack")
            .interaction(&[Card::EndlessOne])
            .battlefield(
                P0,
                &[
                    RABBLE,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::EndlessOne])
            .actions(&[
                ME.casts(Card::EndlessOne),
                ME.x(4),
                stack(2),
                Resolve,
                THEM.life(19),
                Resolve,
                ME.counters(Card::EndlessOne, CounterKind::PlusOne, 4),
            ]),
        Scenario::new("Angry Rabble can put two counters on itself in the main phase")
            .battlefield(P0, ACTIVATION_LANDS)
            .actions(&[
                ME.activates(RABBLE, 1),
                Resolve,
                ME.counters(RABBLE, CounterKind::PlusOne, 2),
                ME.pt(RABBLE, 4, 4),
            ]),
        Scenario::new("Angry Rabble cannot activate its ability in the end step")
            .at(1, P0, TurnStep::End)
            .battlefield(P0, ACTIVATION_LANDS)
            .actions(&[advance_to(1, TurnStep::End), ME.can_activate(RABBLE, false)]),
    ];
}
