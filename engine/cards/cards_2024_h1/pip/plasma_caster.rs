// Generated from the card store by `just card header`: notes go below the end marker.
//! Plasma Caster {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Whenever equipped creature attacks, you get {E}{E} (two energy counters).
//! Pay {E}{E}: Choose target creature that's blocking equipped creature. Flip a coin. If you win
//! the flip, exile the chosen creature. Otherwise, this Equipment deals 1 damage to it.
//! Equip {2}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlasmaCaster
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            2,
        )]))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::InCombatWith(CombatSide::Blocking, &Objects::AttachedTo),
        ])))
        .effect(&sequence(&[
            flip_coin(you()),
            if_else(
                if_you_win_the_flip(),
                &exile(target()),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
            ),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CASTER: &str = Card::PlasmaCaster;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const ELVES: &str = Card::LlanowarElves;
    const WALL: &str = Card::WallOfStone;
    const PIKER: &str = Card::GoblinPiker;
    const SHATTER: &str = Card::Shatter;
    const BOLT: &str = Card::LightningBolt;
    const MOUNTAIN: &str = Card::Mountain;

    const ENERGY: &[Counters] = &[Counters {
        kind: CounterKind::Energy,
        count: 1,
    }];

    const MORE_ENERGY: &[Counters] = &[Counters {
        kind: CounterKind::Energy,
        count: 2,
    }];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "a won flip exiles the blocker of the equipped creature, the only legal target",
        )
        .interaction(&[ELVES, PIKER])
        .seed(0)
        .battlefield(P0, &[CASTER, BEARS, GIANT, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ELVES, PIKER])
        .player_counters(P0, ENERGY)
        .actions(&[
            ME.activates(CASTER, 3),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(GIANT),
            Resolve,
            ME.player_counters(CounterKind::Energy, 3),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, ELVES),
            THEM.chooses(DecisionKind::BlockTarget, BEARS),
            THEM.chooses(DecisionKind::Blocker, PIKER),
            THEM.chooses(DecisionKind::BlockTarget, GIANT),
            ME.activates(CASTER, 2),
            ME.player_counters(CounterKind::Energy, 1),
            Resolve,
            ME.has(Zone::Exile, ELVES, 0),
            THEM.has(Zone::Exile, ELVES, 1),
            THEM.controls(PIKER, 1),
            ME.controls(CASTER, 1),
        ]),
        Scenario::new("a lost flip has the Caster deal 1 damage to the blocker")
            .interaction(&[ELVES, PIKER])
            .seed(2)
            .battlefield(P0, &[CASTER, BEARS, GIANT, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[ELVES, PIKER])
            .player_counters(P0, ENERGY)
            .actions(&[
                ME.activates(CASTER, 3),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(GIANT),
                Resolve,
                ME.player_counters(CounterKind::Energy, 3),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, ELVES),
                THEM.chooses(DecisionKind::BlockTarget, BEARS),
                THEM.chooses(DecisionKind::Blocker, PIKER),
                THEM.chooses(DecisionKind::BlockTarget, GIANT),
                ME.activates(CASTER, 2),
                ME.player_counters(CounterKind::Energy, 1),
                Resolve,
                THEM.has(Zone::Graveyard, ELVES, 1),
                THEM.controls(PIKER, 1),
                ME.controls(CASTER, 1),
            ]),
        Scenario::new("a lost flip deals only 1 damage, so a blocker with toughness 8 survives")
            .interaction(&[WALL, PIKER])
            .seed(2)
            .battlefield(P0, &[CASTER, BEARS, GIANT, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[WALL, PIKER])
            .player_counters(P0, ENERGY)
            .actions(&[
                ME.activates(CASTER, 3),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(GIANT),
                Resolve,
                ME.player_counters(CounterKind::Energy, 3),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, WALL),
                THEM.chooses(DecisionKind::BlockTarget, BEARS),
                THEM.chooses(DecisionKind::Blocker, PIKER),
                THEM.chooses(DecisionKind::BlockTarget, GIANT),
                ME.activates(CASTER, 2),
                ME.player_counters(CounterKind::Energy, 1),
                Resolve,
                THEM.controls(WALL, 1),
                THEM.has(Zone::Exile, WALL, 0),
            ]),
        Scenario::new("a second activation flips only its controller's next coin")
            .interaction(&[WALL, PIKER])
            .seed(4)
            .battlefield(P0, &[CASTER, BEARS, GIANT, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[WALL, PIKER])
            .player_counters(P0, MORE_ENERGY)
            .actions(&[
                ME.activates(CASTER, 3),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(GIANT),
                Resolve,
                ME.player_counters(CounterKind::Energy, 4),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, WALL),
                THEM.chooses(DecisionKind::BlockTarget, BEARS),
                THEM.chooses(DecisionKind::Blocker, PIKER),
                THEM.chooses(DecisionKind::BlockTarget, GIANT),
                ME.activates(CASTER, 2),
                Resolve,
                THEM.controls(WALL, 1),
                ME.activates(CASTER, 2),
                Resolve,
                THEM.has(Zone::Exile, WALL, 1),
                ME.player_counters(CounterKind::Energy, 0),
            ]),
        Scenario::new("the ability still resolves after Shatter destroys the Caster")
            .interaction(&[SHATTER, ELVES, PIKER])
            .seed(0)
            .battlefield(
                P0,
                &[CASTER, BEARS, GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
            )
            .battlefield(P1, &[ELVES, PIKER])
            .hand(P0, &[SHATTER])
            .player_counters(P0, ENERGY)
            .actions(&[
                ME.activates(CASTER, 3),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(GIANT),
                Resolve,
                ME.player_counters(CounterKind::Energy, 3),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, ELVES),
                THEM.chooses(DecisionKind::BlockTarget, BEARS),
                THEM.chooses(DecisionKind::Blocker, PIKER),
                THEM.chooses(DecisionKind::BlockTarget, GIANT),
                ME.activates(CASTER, 2),
                ME.casts(SHATTER),
                Resolve,
                ME.has(Zone::Graveyard, CASTER, 1),
                ME.player_counters(CounterKind::Energy, 1),
                Resolve,
                THEM.has(Zone::Exile, ELVES, 1),
            ]),
        Scenario::new("the ability does nothing once the equipped creature has died")
            .interaction(&[BOLT, ELVES, PIKER])
            .seed(0)
            .battlefield(P0, &[CASTER, BEARS, GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[ELVES, PIKER])
            .hand(P0, &[BOLT])
            .player_counters(P0, ENERGY)
            .actions(&[
                ME.activates(CASTER, 3),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(GIANT),
                Resolve,
                ME.player_counters(CounterKind::Energy, 3),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, ELVES),
                THEM.chooses(DecisionKind::BlockTarget, BEARS),
                THEM.chooses(DecisionKind::Blocker, PIKER),
                THEM.chooses(DecisionKind::BlockTarget, GIANT),
                ME.activates(CASTER, 2),
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.player_counters(CounterKind::Energy, 1),
                Resolve,
                THEM.has(Zone::Exile, ELVES, 0),
                THEM.controls(ELVES, 1),
            ]),
        Scenario::new("the ability does nothing once the targeted blocker has died")
            .interaction(&[BOLT, ELVES, PIKER])
            .seed(0)
            .battlefield(P0, &[CASTER, BEARS, GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[ELVES, PIKER])
            .hand(P0, &[BOLT])
            .player_counters(P0, ENERGY)
            .actions(&[
                ME.activates(CASTER, 3),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(GIANT),
                Resolve,
                ME.player_counters(CounterKind::Energy, 3),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, ELVES),
                THEM.chooses(DecisionKind::BlockTarget, BEARS),
                THEM.chooses(DecisionKind::Blocker, PIKER),
                THEM.chooses(DecisionKind::BlockTarget, GIANT),
                ME.activates(CASTER, 2),
                ME.casts(BOLT),
                ME.targets(ELVES),
                Resolve,
                THEM.has(Zone::Graveyard, ELVES, 1),
                ME.player_counters(CounterKind::Energy, 1),
                Resolve,
                THEM.has(Zone::Exile, ELVES, 0),
                stack(0),
                THEM.controls(PIKER, 1),
            ]),
    ];
}
