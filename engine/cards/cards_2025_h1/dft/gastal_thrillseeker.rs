// Generated from the card store by `just card header`: notes go below the end marker.
//! Gastal Thrillseeker {B}{R}
//! Creature — Lizard Berserker, 2/3
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! When this creature enters, it deals 1 damage to target opponent and you gain 1 life.
//! Max speed — This creature has deathtouch and haste.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GastalThrillseeker
    .abilities(&[
        Ability::start_your_engines(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                deal_damage_to(target_player(), 1),
                gain_life(you(), 1),
            ])),
        Ability::max_speed(Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::DEATHTOUCH),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GASTAL: &str = Card::GastalThrillseeker;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Entering on its controller's turn, it drains one and raises speed to 2")
            .battlefield(P0, &[Card::Swamp, Card::Mountain])
            .hand(P0, &[GASTAL])
            .actions(&[
                ME.casts(GASTAL),
                Resolve,
                ME.speed(1),
                Resolve,
                THEM.life(19),
                ME.life(21),
                Resolve,
                ME.speed(2),
            ]),
        Scenario::new("At max speed it has deathtouch and haste the turn it enters")
            .battlefield(P0, &[Card::Swamp, Card::Mountain])
            .hand(P0, &[GASTAL])
            .speed(P0, 4)
            .actions(&[
                ME.casts(GASTAL),
                Resolve,
                Resolve,
                ME.speed(4),
                stack(0),
                THEM.life(19),
                ME.passes(),
                ME.attacks_with(GASTAL),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
        Scenario::new("At max speed its deathtouch kills a larger blocker")
            .battlefield(P0, &[GASTAL])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .speed(P0, 4)
            .actions(&[
                ME.attacks_with(GASTAL),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                ME.has(Zone::Graveyard, GASTAL, 1),
            ]),
        Scenario::new("Below max speed it has neither deathtouch nor haste")
            .battlefield(P0, &[GASTAL])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .speed(P0, 3)
            .actions(&[
                ME.attacks_with(GASTAL),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.controls(Prop::GreenWhiteCreature, 1),
                ME.has(Zone::Graveyard, GASTAL, 1),
            ]),
        Scenario::new("Entering on an opponent's turn, it drains one and raises no speed")
            .interaction(&[Card::ChordOfCalling])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Forest; 5])
            .hand(P0, &[Card::ChordOfCalling])
            .library(P0, &[GASTAL, Card::Forest])
            .actions(&[
                ME.casts(Card::ChordOfCalling),
                ME.x(2),
                Resolve,
                ME.picks_up_to(GASTAL),
                Resolve,
                THEM.life(19),
                ME.life(21),
                ME.speed(1),
            ]),
    ];
}
