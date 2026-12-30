// Generated from the card store by `just card header`: notes go below the end marker.
//! Turf War {4}{R}
//! Enchantment
//!
//! When this enchantment enters, for each player, put a contested counter on target land that
//! player controls.
//! Whenever a creature deals combat damage to a player, if that player controls one or more lands
//! with contested counters on them, that creature's controller gains control of one of those lands
//! of their choice and untaps it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const CONTESTED_LANDS: Objects = permanents_controlled_by(
    &Players::ThatPlayer,
    Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::WithCounter(Some(CounterKind::Contested)),
    ]),
);

const ITS_CONTROLLER: Players = Players::ControllerOf(Objects::TriggeredOn);

const DAMAGES_A_PLAYER: Trigger = Trigger::deals_damage(
    Subject::A(Filter::Types(Types::CREATURE)),
    Dealing::Combat,
    DealtTo::Player,
);

pub static CARD: CardDef = Printed::TurfWar
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(Filter::Types(Types::LAND)).one_for_each_player())
            .effect(&add_counters(target(), CounterKind::Contested, 1)),
        Ability::triggered(&DAMAGES_A_PLAYER)
            .only_if(&Condition::Compare(
                Amount::Count(&CONTESTED_LANDS),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                choose(
                    ITS_CONTROLLER,
                    CONTESTED_LANDS,
                    Prompt::new(Purpose::Choose).most(1),
                ),
                modify(
                    those(),
                    &[Modification::ControlBy(&ITS_CONTROLLER)],
                    Duration::Indefinite,
                ),
                Effect::Untap(those()),
            ])),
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

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Turf War marks one land of each player in a four-seat game")
            .seats(4)
            .battlefield(P0, &[Card::Mountain; 5])
            .hand(P0, &[Card::TurfWar])
            .battlefield(P1, &[Card::Island])
            .battlefield(P2, &[Card::Forest])
            .battlefield(P3, &[Card::Swamp])
            .actions(&[
                ME.casts(Card::TurfWar),
                Resolve,
                ME.targets(Card::Mountain),
                ME.targets(Card::Island),
                ME.targets(Card::Forest),
                Resolve,
                ME.counters(Card::Mountain, CounterKind::Contested, 1),
                Player(P2).counters(Card::Forest, CounterKind::Contested, 1),
                Player(P3).counters(Card::Swamp, CounterKind::Contested, 1),
            ]),
        Scenario::new("Another player's creature takes a chosen contested land of the player hit")
            .seats(3)
            .battlefield(P0, &[Card::TurfWar])
            .battlefield(P1, &[Card::GrizzlyBears])
            .permanents(
                P2,
                &[
                    Permanent::new(Card::Forest)
                        .counters(CounterKind::Contested, 1)
                        .tapped(),
                    Permanent::new(Card::Island).counters(CounterKind::Contested, 1),
                ],
            )
            .at(1, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.attacks_with(Card::GrizzlyBears),
                at(THEM, Player(P2)),
                THEM.picks(Card::Forest),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.controls(Card::Forest, 1),
                THEM.tapped(Card::Forest, 0),
                Player(P2).controls(Card::Island, 1),
            ]),
    ];
}
