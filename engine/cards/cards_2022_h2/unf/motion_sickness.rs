// Generated from the card store by `just card header`: notes go below the end marker.
//! Motion Sickness {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature doesn't untap during its controller's untap step.
//! Whenever you visit an Attraction, you may attach this Aura to target tapped creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MotionSickness
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::visits(Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&may(you(), &attach(this(), target()))),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AURA: &str = Card::MotionSickness;
    const CUTTER: &str = Card::LineCutter;
    const RIDE: &str = Card::MerryGoRound;
    const DIE: &str = Card::SixSidedDie;
    const TWIDDLE: &str = Card::Twiddle;
    /// The creature P0 enchants.
    const HOST: &str = Prop::Vanilla;
    const OTHER: &str = Prop::GreenCreature;
    const THIRD: &str = Prop::Flier;

    /// P0 has Motion Sickness to cast on P1's `HOST`, and Line Cutter to roll to visit after it.
    /// P1's `OTHER` and `THIRD` are tapped.
    const BOARD: Scenario = Scenario::setup()
        .interaction(&[CUTTER, RIDE])
        .rolls(&[6])
        .battlefield(
            P0,
            &[
                RIDE,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
            ],
        )
        .hand(P0, &[AURA, CUTTER])
        .library(P0, &[Card::Island; 3])
        .library(P1, &[Card::Island; 3])
        .permanents(
            P1,
            &[
                Permanent::new(HOST),
                Permanent::new(OTHER).tapped(),
                Permanent::new(THIRD).tapped(),
            ],
        );

    pub const SCENARIOS: &[Scenario] = &[
        BOARD
            .titled("a visit may move Motion Sickness, which keeps the new creature tapped")
            .actions(&[
                ME.casts(AURA),
                ME.targets(HOST),
                Resolve,
                Resolve,
                THEM.tapped(HOST, 1),
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, RIDE),
                ME.targets(OTHER),
                Resolve,
                ME.yes(),
                // Moving the Aura is not entering: nothing new triggers.
                Resolve,
                stack(0),
                advance_to(2, TurnStep::Upkeep),
                THEM.tapped(HOST, 0),
                THEM.tapped(OTHER, 1),
                THEM.tapped(THIRD, 0),
            ]),
        BOARD
            .titled("declining the move leaves Motion Sickness on its creature")
            .actions(&[
                ME.casts(AURA),
                ME.targets(HOST),
                Resolve,
                Resolve,
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, RIDE),
                ME.targets(OTHER),
                Resolve,
                ME.no(),
                Resolve,
                stack(0),
                advance_to(2, TurnStep::Upkeep),
                THEM.tapped(HOST, 1),
                THEM.tapped(OTHER, 0),
            ]),
        BOARD
            .titled("a target untapped in response leaves Motion Sickness where it was")
            .interaction(&[CUTTER, RIDE, TWIDDLE])
            .hand(P0, &[AURA, CUTTER, TWIDDLE])
            .battlefield(
                P0,
                &[
                    RIDE,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(AURA),
                ME.targets(HOST),
                Resolve,
                Resolve,
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, RIDE),
                ME.targets(OTHER),
                ME.casts(TWIDDLE),
                ME.targets(OTHER),
                Resolve,
                ME.yes(),
                THEM.tapped(OTHER, 0),
                Resolve,
                Resolve,
                stack(0),
                advance_to(2, TurnStep::Upkeep),
                THEM.tapped(HOST, 1),
            ]),
        BOARD
            .titled("two Attractions visited by one roll move Motion Sickness twice")
            .battlefield(
                P0,
                &[
                    RIDE,
                    RIDE,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(AURA),
                ME.targets(HOST),
                Resolve,
                Resolve,
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, RIDE),
                ME.chooses(DecisionKind::TriggerOrder, RIDE),
                ME.chooses(DecisionKind::TriggerOrder, AURA),
                ME.targets(OTHER),
                ME.targets(THIRD),
                Resolve,
                ME.yes(),
                Resolve,
                ME.yes(),
                stack(2),
                Resolve,
                Resolve,
                stack(0),
                advance_to(2, TurnStep::Upkeep),
                THEM.tapped(HOST, 0),
                THEM.tapped(OTHER, 1),
                THEM.tapped(THIRD, 0),
            ]),
        BOARD
            .titled("an ordinary d6 roll is no visit")
            .interaction(&[DIE, RIDE])
            .hand(P0, &[AURA, DIE])
            .actions(&[
                ME.casts(AURA),
                ME.targets(HOST),
                Resolve,
                Resolve,
                ME.casts(DIE),
                ME.targets(THIRD),
                Resolve,
                stack(0),
                THEM.has(Zone::Exile, THIRD, 1),
            ]),
        Scenario::new("another player's visit does not trigger Motion Sickness")
            .interaction(&[RIDE])
            .rolls(&[6])
            .battlefield(P0, &[Card::Island; 4])
            .hand(P0, &[AURA])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .battlefield(P1, &[RIDE, HOST])
            .actions(&[
                ME.casts(AURA),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                // Only the Ride's own visit waits.
                stack(1),
                Resolve,
                stack(0),
                THEM.tapped(HOST, 1),
            ]),
        BOARD
            .titled("a visit with no tapped creature does nothing")
            .interaction(&[CUTTER, RIDE, TWIDDLE])
            .hand(P0, &[AURA, CUTTER, TWIDDLE])
            .battlefield(
                P0,
                &[
                    RIDE,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .permanents(P1, &[Permanent::new(HOST)])
            .actions(&[
                ME.casts(AURA),
                Resolve,
                Resolve,
                ME.casts(TWIDDLE),
                ME.targets(HOST),
                Resolve,
                ME.yes(),
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, RIDE),
                // Motion Sickness's trigger has no target, so only the Ride's is put on the stack.
                stack(1),
                Resolve,
                stack(0),
                THEM.tapped(HOST, 0),
            ]),
    ];
}
