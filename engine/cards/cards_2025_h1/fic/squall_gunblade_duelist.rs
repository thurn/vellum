// Generated from the card store by `just card header`: notes go below the end marker.
//! Squall, Gunblade Duelist {R}{W}{B}
//! Legendary Creature — Human Mercenary, 3/2
//!
//! First strike
//! As Squall enters, choose a number.
//! Whenever one or more creatures attack one of your opponents, if any of those creatures have
//! power or toughness equal to the chosen number, Squall deals damage equal to its power to
//! defending player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If any of those creatures have power or toughness equal to the chosen number."
const ONE_HAS_THE_NUMBER: Condition = exists(&Objects::Matching(
    &Objects::Carried,
    Filter::ChosenNumberIs(&[Stat::Power, Stat::Toughness]),
));

pub static CARD: CardDef = Printed::SquallGunbladeDuelist
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::replacing(&Replacement::choose_number_as_enters()),
        Ability::triggered(&const { Trigger::attack_group_at_opponent(Filter::Any) })
            .only_if(&ONE_HAS_THE_NUMBER)
            .effect(&Effect::DealDamage {
                to: Recipients::Players(defending_player()),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn at(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    const SQUALL: &str = Card::SquallGunbladeDuelist;
    const BOLT: &str = Card::LightningBolt;
    const GROWTH: &str = Card::GiantGrowth;

    pub const SCENARIOS: &[Scenario] = &[
        // P1 attacks P2 with a 2/2, and P0 with a 2/1 that attacks no opponent of Squall's.
        Scenario::new("Squall damages the opponent another opponent attacks")
            .seats(3)
            .battlefield(P0, &[Card::Mountain, Card::Plains, Card::Swamp])
            .hand(P0, &[SQUALL])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .library(P2, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(SQUALL),
                Resolve,
                ME.chooses_number(2),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                at(THEM, ME),
                THEM.attacks_with(Prop::GreenCreature),
                at(THEM, Player(P2)),
                stack(1),
                Resolve,
                ME.life(20),
                THEM.life(20),
                Player(P2).life(17),
            ]),
        // Of the two players attacked, only the one whose attackers have the number.
        Scenario::new("Each attacked opponent is asked about apart")
            .seats(3)
            .hand(P0, &[SQUALL])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Plains,
                    Card::Swamp,
                    Prop::GreenWhiteCreature,
                    Prop::GreenCreature,
                ],
            )
            .actions(&[
                ME.casts(SQUALL),
                Resolve,
                ME.chooses_number(2),
                ME.attacks_with(Prop::GreenWhiteCreature),
                at(ME, THEM),
                ME.attacks_with(Prop::GreenCreature),
                at(ME, Player(P2)),
                stack(1),
                Resolve,
                THEM.life(20),
                Player(P2).life(17),
            ]),
        // The creature with the number has left, and is read as it last existed.
        Scenario::new("An attacker that died still had the chosen number")
            .interaction(&[BOLT])
            .seats(3)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Plains,
                    Card::Swamp,
                    Card::Mountain,
                    Prop::GreenWhiteCreature,
                    Prop::GreenCreature,
                ],
            )
            .hand(P0, &[SQUALL, BOLT])
            .actions(&[
                ME.casts(SQUALL),
                Resolve,
                ME.chooses_number(2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenWhiteCreature),
                at(ME, THEM),
                ME.attacks_with(Prop::GreenCreature),
                at(ME, THEM),
                stack(1),
                ME.casts(BOLT),
                ME.targets(Prop::GreenCreature),
                Resolve,
                stack(1),
                Resolve,
                THEM.life(17),
                Player(P2).life(20),
            ]),
        // It is asked again as the ability resolves.
        Scenario::new("An attacker that grew no longer has the chosen number")
            .interaction(&[GROWTH])
            .seats(3)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Plains,
                    Card::Swamp,
                    Card::Forest,
                    Prop::GreenCreature,
                ],
            )
            .hand(P0, &[SQUALL, GROWTH])
            .actions(&[
                ME.casts(SQUALL),
                Resolve,
                ME.chooses_number(2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                at(ME, THEM),
                stack(1),
                ME.casts(GROWTH),
                ME.targets(Prop::GreenCreature),
                Resolve,
                Resolve,
                THEM.life(20),
            ]),
    ];
}
