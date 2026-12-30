// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror-Style Master {4}{R}{R}
//! Creature — Human Warrior, 3/3
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! Whenever this creature attacks, for each attacking modified creature you control, create a
//! tapped and attacking token that's a copy of that creature. Exile those tokens at end of combat.
//! (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Printed below backup, so backup grants it ([`backup_effects`]'s grants index `Face::grants`).
const ATTACK: Ability = whenever_attacks(&sequence(&[
    create_copies_arriving(
        you(),
        permanents(Filter::All(&[
            creature(),
            Filter::Attacking,
            Filter::Modified,
            yours(),
        ])),
        Amount::Fixed(1),
        None,
        &const { Arrival::attacking(Players::EachOpponent) },
    ),
    delay_with(2, those()),
]));

pub static CARD: CardDef = Printed::MirrorStyleMaster
    .abilities(&[
        backup(&sequence(&backup_effects(1, &[Modification::grant(0)]))),
        ATTACK,
        // The delayed ability that the attack trigger creates.
        Ability::triggered(
            &const { Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next() },
        )
        .effect(&exile(Objects::Carried)),
    ])
    .grants(&[ATTACK])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_card::Seat;

    const MASTER: &str = Card::MirrorStyleMaster;
    const ASSAULT: &str = Card::RelentlessAssault;
    const MOUNTAIN: &str = Card::Mountain;
    /// A 2/2 and a 2/1.
    const BEAR: &str = Prop::GreenCreature;
    const ELK: &str = Prop::Vanilla;

    const THIRD: Player = Player(P2);

    const fn attacks(defender: Seat) -> Action {
        ME.answers(
            DecisionKind::AttackTarget,
            Pick::Player { player: defender },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The Bear is modified by its counter, which its token does not copy, and the Elk and the
        // Master itself are not modified. The token attacks the player its creator chooses.
        Scenario::new("The token of a modified attacker attacks a player its creator chooses")
            .seats(3)
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[MASTER, ELK])
            .permanents(
                P0,
                &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P1, &[ELK])
            .actions(&[
                ME.attacks_with(MASTER),
                attacks(P1),
                ME.attacks_with(ELK),
                attacks(P1),
                ME.attacks_with(BEAR),
                attacks(P1),
                Resolve,
                attacks(P2),
                ME.attacking(BEAR, 2),
                ME.attacking(ELK, 1),
                ME.attacking(MASTER, 1),
                ME.token_pt(BEAR, 2, 2),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(BEAR, 1),
                THEM.life(12),
                THIRD.life(18),
            ]),
        Scenario::new("A creature given the ability by backup copies itself as it attacks")
            .hand(P0, &[MASTER])
            .battlefield(
                P0,
                &[
                    BEAR, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ],
            )
            .actions(&[
                ME.casts(MASTER),
                Resolve,
                ME.targets(BEAR),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                Resolve,
                ME.attacking(BEAR, 2),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(BEAR, 1),
                THEM.life(15),
            ]),
        Scenario::new("The tokens of each combat of a turn are exiled as that combat ends")
            .interaction(&[ASSAULT])
            .at(1, P0, TurnStep::BeginningOfCombat)
            .hand(P0, &[ASSAULT])
            .battlefield(P0, &[MASTER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .permanents(
                P0,
                &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.attacks_with(MASTER),
                ME.attacks_with(BEAR),
                Resolve,
                ME.controls(BEAR, 2),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(BEAR, 1),
                THEM.life(12),
                ME.casts(ASSAULT),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MASTER),
                ME.attacks_with(BEAR),
                Resolve,
                ME.controls(BEAR, 2),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(BEAR, 1),
                THEM.life(4),
            ]),
    ];
}
