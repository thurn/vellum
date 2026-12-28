// Generated from the card store by `just card header`: notes go below the end marker.
//! Professor Hojo {1}{G}
//! Legendary Creature — Human Scientist, 2/2
//!
//! The first activated ability you activate during your turn that targets a creature you control
//! costs {2} less to activate.
//! Whenever one or more creatures you control become the target of an activated ability, draw a
//! card. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProfessorHojo
    .abilities(&[
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost::first_targeting_own_creature(2),
        )),
        Ability::triggered(&Trigger::become_target_of_activated_ability(
            creature_you_control(),
        ))
        .triggers_once_each_turn()
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOJO: &str = Card::ProfessorHojo;
    /// "{3}, {T}: Target creature gets -2/-0 until end of turn."
    const STAFF: &str = Card::StaffOfZegon;
    /// "{3}, {T}: Untap target creature."
    const SADDLEBAGS: &str = Card::JandorsSaddlebags;

    const fn with_both(title: &'static str) -> Scenario {
        Scenario::new(title)
            .battlefield(
                P0,
                &[
                    HOJO,
                    Prop::Vanilla,
                    STAFF,
                    SADDLEBAGS,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .library(P0, &[Card::Forest; 3])
            .interaction(&[STAFF, SADDLEBAGS])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // {3} costs {1} the first time and {3} the second, and only the first draws a card.
        with_both("the first ability aimed at a creature of yours costs less and draws").actions(
            &[
                ME.activates(STAFF, 0),
                ME.targets(Prop::Vanilla),
                ME.tapped(Card::Island, 1),
                stack(2),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
                Resolve,
                ME.activates(SADDLEBAGS, 0),
                ME.targets(Prop::Vanilla),
                ME.tapped(Card::Island, 4),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
            ],
        ),
        // An ability aimed at an opponent's creature costs {3}, and the next is still the first.
        with_both("an ability aimed at an opponent's creature is not the first").actions(&[
            ME.activates(STAFF, 0),
            ME.targets(Prop::GreenCreature),
            ME.tapped(Card::Island, 3),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, Card::Forest, 0),
            ME.activates(SADDLEBAGS, 0),
            ME.targets(Prop::Vanilla),
            ME.tapped(Card::Island, 4),
            stack(2),
            Resolve,
            ME.has(Zone::Hand, Card::Forest, 1),
        ]),
        // On another player's turn the ability costs {3}, and still draws a card.
        with_both("an ability on an opponent's turn costs as much as it says")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[Card::Forest])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                THEM.passes(),
                ME.activates(STAFF, 0),
                ME.targets(Prop::Vanilla),
                ME.tapped(Card::Island, 3),
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
        // An opponent's ability costs what it says, and draws Hojo's controller a card.
        Scenario::new("an opponent's ability aimed at a creature of yours draws a card")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[HOJO])
            .battlefield(P1, &[STAFF, Card::Island, Card::Island, Card::Island])
            .library(P0, &[Card::Forest; 3])
            .library(P1, &[Card::Island; 3])
            .interaction(&[STAFF])
            .actions(&[
                THEM.activates(STAFF, 0),
                THEM.tapped(Card::Island, 3),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
                THEM.has(Zone::Hand, Card::Island, 0),
            ]),
        // Of three players, the one who controls the creature draws, whoever aims at it.
        Scenario::new("with three players only the creature's controller draws")
            .seats(3)
            .at(3, P2, TurnStep::PrecombatMain)
            .battlefield(P0, &[HOJO])
            .battlefield(P1, &[HOJO])
            .battlefield(P2, &[STAFF, Card::Island, Card::Island, Card::Island])
            .library(P0, &[Card::Forest; 3])
            .library(P1, &[Card::Swamp; 3])
            .library(P2, &[Card::Island; 3])
            .interaction(&[STAFF])
            .actions(&[
                Player(P2).activates(STAFF, 0),
                Player(P2).targets(HOJO),
                stack(2),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
                THEM.has(Zone::Hand, Card::Swamp, 0),
            ]),
    ];
}
