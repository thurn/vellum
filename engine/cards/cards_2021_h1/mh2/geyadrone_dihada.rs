// Generated from the card store by `just card header`: notes go below the end marker.
//! Geyadrone Dihada {1}{U}{B}{R}
//! Legendary Planeswalker — Dihada, loyalty 4
//!
//! Protection from permanents with corruption counters on them
//! +1: Each opponent loses 2 life and you gain 2 life. Put a corruption counter on up to one other
//! target creature or planeswalker.
//! −3: Gain control of target creature or planeswalker until end of turn. Untap it and put a
//! corruption counter on it. It gains haste until end of turn.
//! −7: Gain control of each permanent with a corruption counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeyadroneDihada
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &with_counter(CounterKind::Corruption),
            ))],
        }),
        Ability::activated(Cost::loyalty(1))
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                )
                .other(),
            )
            .effect(&sequence(&[
                lose_life(each_opponent(), 2),
                gain_life(you(), 2),
                add_counters(target(), CounterKind::Corruption, 1),
            ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                add_counters(target(), CounterKind::Corruption, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::loyalty(-7)).effect(&modify(
            permanents(with_counter(CounterKind::Corruption)),
            &[Modification::Control],
            Duration::Indefinite,
        )),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::And, Join::Stop]),
        Wording::of(2)
            .joined(&[Join::Stop, Join::And, Join::Stop])
            .refers(&[(0, Reference::It)]),
        Wording::of(3).refers(&[(0, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DIHADA: &str = Card::GeyadroneDihada;
    const BEARS: &str = Card::GrizzlyBears;
    const MYR: &str = Card::PerilousMyr;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature with a corruption counter deals Dihada no combat damage")
            .battlefield(P0, &[DIHADA])
            .battlefield(P1, &[BEARS])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.activates(DIHADA, 1),
                ME.target_count(1),
                Resolve,
                ME.life(22),
                THEM.life(18),
                THEM.counters(BEARS, CounterKind::Corruption, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(BEARS),
                THEM.chooses(DecisionKind::AttackTarget, DIHADA),
                advance_to(2, TurnStep::PostcombatMain),
                ME.has_loyalty(DIHADA, 5),
            ]),
        // The Myr has left the battlefield as its ability chooses a target, and had a counter as
        // it last was there, so the ability can target Bears and players and not Dihada.
        Scenario::new("a corrupted Perilous Myr that died can't target Dihada")
            .interaction(&[MYR, BOLT])
            .battlefield(P0, &[DIHADA, Card::Mountain, BEARS])
            .permanents(
                P1,
                &[Permanent::new(MYR).counters(CounterKind::Corruption, 1)],
            )
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(MYR),
                Resolve,
                THEM.deciding(DecisionKind::Target, 3),
                THEM.targets(BEARS),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.has_loyalty(DIHADA, 4),
            ]),
        Scenario::new("the last ability takes each permanent with a corruption counter")
            .interaction(&[MYR])
            .permanents(
                P0,
                &[Permanent::new(DIHADA).counters(CounterKind::Loyalty, 7)],
            )
            .permanents(
                P1,
                &[
                    Permanent::new(MYR).counters(CounterKind::Corruption, 1),
                    Permanent::new(BEARS),
                ],
            )
            .actions(&[
                ME.activates(DIHADA, 3),
                Resolve,
                ME.controls(MYR, 1),
                THEM.controls(BEARS, 1),
                THEM.controls(MYR, 0),
            ]),
        // The Bears were under P0's control all along, so gaining control of them changes nothing.
        Scenario::new("the last ability leaves your own creature able to attack")
            .permanents(
                P0,
                &[
                    Permanent::new(DIHADA).counters(CounterKind::Loyalty, 7),
                    Permanent::new(BEARS).counters(CounterKind::Corruption, 1),
                ],
            )
            .actions(&[
                ME.activates(DIHADA, 3),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
