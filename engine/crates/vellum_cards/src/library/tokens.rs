//! Tokens ([CR 111](https://yawgatog.com/resources/magic-rules/#R111)).

use vellum_engine::state::CounterKind::Poison;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::tokens::{HUMAN_TOKEN, TREASURE_TOKEN};
use crate::{names, props};

const ADELINE: &str = names::ADELINE_RESPLENDENT_CATHAR;
const PARALLEL_LIVES: &str = names::PARALLEL_LIVES;
const STAFF: &str = names::STAFF_OF_THE_STORYTELLER;
const SPIRIT_TOKEN: &str = cards_2023_h1::onc::staff_of_the_storyteller::SPIRIT_TOKEN;

const RIDER: &str = names::FLAMERUSH_RIDER;

const MOBILIZER: &str = names::DALKOVAN_PACKBEASTS;
const WARRIOR: &str = cards_2025_h1::tdm::dalkovan_packbeasts::WARRIOR.name;

/// Created attackers are in combat and are sacrificed by the delayed trigger (CR 702.181a).
pub const MOBILIZE: &[Scenario] = &[
    Scenario::new("Mobilize Warriors attack and are sacrificed at the next end step")
        .battlefield(P0, &[MOBILIZER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MOBILIZER),
            Resolve,
            ME.attacking(WARRIOR, 3),
            ME.tapped(WARRIOR, 3),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(WARRIOR, 3),
            THEM.life(17),
            advance_to(1, TurnStep::End),
            ME.controls(WARRIOR, 3),
            Resolve,
            ME.controls(WARRIOR, 0),
        ]),
    Scenario::new("Mobilize Warriors can attack different defenders")
        .battlefield(P0, &[MOBILIZER])
        .battlefield(P1, &[props::PLANESWALKER.card])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MOBILIZER),
            ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            ME.chooses(DecisionKind::AttackTarget, props::PLANESWALKER.card),
            ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            THEM.has_loyalty(props::PLANESWALKER.card, 2),
        ]),
];

/// A token copy created "tapped and attacking" is in combat as it arrives (CR 508.4), deals
/// combat damage beside the creatures that were declared, and its delayed trigger exiles it
/// at end of combat: Flamerush Rider copies the 2/1 attacking beside it, so the defending
/// player takes 3 + 2 + 2.
pub const ARRIVING_COPIES: &[Scenario] = &[Scenario::new(
    "A copy created tapped and attacking deals combat damage and is exiled at end of combat",
)
.battlefield(P0, &[RIDER, props::VANILLA.card])
.library(P0, &[names::PLAINS])
.library(P1, &[names::PLAINS])
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(RIDER),
    ME.attacks_with(props::VANILLA.card),
    advance_to(1, TurnStep::DeclareAttackers),
    Resolve,
    ME.attacking(props::VANILLA.card, 2),
    ME.tapped(props::VANILLA.card, 2),
    advance_to(1, TurnStep::EndOfCombat),
    THEM.life(13),
    Resolve,
    ME.controls(props::VANILLA.card, 1),
])];

/// A token put onto the battlefield attacking deals combat damage with the creatures that
/// were declared ([CR 508.4](https://yawgatog.com/resources/magic-rules/#R5084)): "If a
/// creature is put onto the battlefield attacking, its controller chooses which defending
/// player, planeswalker a defending player controls, or battle a defending player protects
/// it's attacking as it enters the battlefield". With it there are two creatures, so two
/// damage from the one declared and one from the token.
pub const ATTACKING: &[Scenario] =
    &[
        Scenario::new("A token created attacking deals combat damage")
            .permanents(P0, &[Permanent::new(ADELINE)])
            .library(P0, &[names::PLAINS])
            .library(P1, &[names::PLAINS])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, ADELINE),
                Action::Resolve,
                Action::assert(Assertion::Attacking {
                    player: P0,
                    card: HUMAN_TOKEN,
                    count: 1,
                }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::CombatDamage,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
    ];

/// A copy of a permanent the effect exiled is of the permanent as it last was, and each
/// player who creates one owns theirs
/// ([CR 111.2](https://yawgatog.com/resources/magic-rules/#R1112)): "The player who creates
/// a token is its owner. The token enters the battlefield under that player's control." The
/// permanent's controller creates none.
pub const COPIES: &[Scenario] =
    &[
        Scenario::new(
            "A copy of an exiled permanent is made by the players who did not control it",
        )
        .permanents(
            P0,
            &[
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[names::FRACTURED_IDENTITY])
        .library(P0, &[names::PLAINS])
        .permanents(P1, &[Permanent::new(props::ARTIFACT.card)])
        .library(P1, &[names::PLAINS])
        .actions(&[
            Action::cast(P0, names::FRACTURED_IDENTITY),
            Action::Resolve,
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(props::ARTIFACT.card),
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: props::ARTIFACT.card,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: props::ARTIFACT.card,
                count: 0,
            }),
        ]),
    ];

/// A replacement effect that multiplies tokens created under your control applies once per
/// permanent (CR 614.5), does not apply to an opponent's tokens, and preserves attributes such
/// as entering tapped and attacking.
pub const DOUBLED: &[Scenario] = &[
    Scenario::new("Parallel Lives doubles a token created by an effect")
        .interaction(&[STAFF])
        .permanents(
            P0,
            &[
                Permanent::new(PARALLEL_LIVES),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
            ],
        )
        .hand(P0, &[STAFF])
        .library(P0, &[names::PLAINS])
        .library(P1, &[names::PLAINS])
        .actions(&[
            Action::cast(P0, STAFF),
            Action::Resolve,
            Action::Resolve,
            Action::assert(Assertion::Controls {
                player: P0,
                card: SPIRIT_TOKEN,
                count: 2,
            }),
        ]),
    Scenario::new("Two Parallel Lives make four tokens without asking")
        .interaction(&[STAFF])
        .permanents(
            P0,
            &[
                Permanent::new(PARALLEL_LIVES),
                Permanent::new(PARALLEL_LIVES),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
            ],
        )
        .hand(P0, &[STAFF])
        .library(P0, &[names::PLAINS])
        .library(P1, &[names::PLAINS])
        .actions(&[
            Action::cast(P0, STAFF),
            Action::Resolve,
            Action::Resolve,
            Action::assert(Assertion::Controls {
                player: P0,
                card: SPIRIT_TOKEN,
                count: 4,
            }),
        ]),
    Scenario::new("Parallel Lives does not double an opponent's tokens")
        .interaction(&[STAFF])
        .permanents(P0, &[Permanent::new(PARALLEL_LIVES)])
        .permanents(
            P1,
            &[Permanent::new(names::PLAINS), Permanent::new(names::PLAINS)],
        )
        .hand(P1, &[STAFF])
        .library(P0, &[names::PLAINS])
        .library(P1, &[names::PLAINS])
        .actions(&[
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P1, STAFF),
            Action::Resolve,
            Action::Resolve,
            Action::assert(Assertion::Controls {
                player: P1,
                card: SPIRIT_TOKEN,
                count: 1,
            }),
        ]),
    Scenario::new("Parallel Lives doubles a token created tapped and attacking")
        .interaction(&[ADELINE])
        .permanents(
            P0,
            &[Permanent::new(PARALLEL_LIVES), Permanent::new(ADELINE)],
        )
        .library(P0, &[names::PLAINS])
        .library(P1, &[names::PLAINS])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::pass(P0),
            Action::choose(P0, DecisionKind::Attacker, ADELINE),
            Action::Resolve,
            Action::assert(Assertion::Attacking {
                player: P0,
                card: HUMAN_TOKEN,
                count: 2,
            }),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::CombatDamage,
            },
            Action::assert(Assertion::Life {
                player: P1,
                life: 15,
            }),
        ]),
];

/// A Treasure's mana ability: "{T}, Sacrifice this token: Add one mana of any color." Many cards
/// create Treasures, and this exercises the ability in each such card's check, which plays no
/// other card's scenarios. A token is in a game only through a card that creates it, here the
/// Hullbreacher in the opponent's hand.
pub const TREASURE: &[Scenario] = &[Scenario::new("A Treasure is sacrificed to pay for a spell")
    .interaction(&[names::HULLBREACHER])
    .permanents(P0, &[Permanent::token(TREASURE_TOKEN)])
    .hand(P0, &[props::EQUIPMENT.card])
    .hand(P1, &[names::HULLBREACHER])
    .actions(&[
        ME.casts(props::EQUIPMENT.card),
        Resolve,
        ME.controls(TREASURE_TOKEN, 0),
        ME.controls(props::EQUIPMENT.card, 1),
    ])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
const CHORUS: &str = names::CRAWLING_CHORUS;
const SHEPHERD: &str = names::BASILICA_SHEPHERD;
const OVERSEER: &str = names::MITE_OVERSEER;
const HIVEMASTER: &str = names::STINGING_HIVEMASTER;
const MITE: &str = "Phyrexian Mite Token";

/// Toxic 1 of the Mite that Crawling Chorus leaves as it dies (CR 702.164c).
const CHORUS_MITE: &[Scenario] =
    &[
        Scenario::new("The Phyrexian Mite of a dead Crawling Chorus gives a poison counter")
            .battlefield(P0, &[CHORUS])
            .battlefield(P1, &[names::MOUNTAIN])
            .hand(P1, &[names::LIGHTNING_BOLT])
            .library(P0, &[names::PLAINS, names::PLAINS])
            .library(P1, &[names::MOUNTAIN, names::MOUNTAIN])
            .interaction(&[names::LIGHTNING_BOLT])
            .actions(&[
                THEM.casts(names::LIGHTNING_BOLT),
                THEM.targets(CHORUS),
                ME.controls(MITE, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MITE),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.player_counters(Poison, 1),
                THEM.life(19),
            ]),
    ];

/// Toxic 1 of one of the Mites that Basilica Shepherd's entering creates (CR 702.164c).
const SHEPHERD_MITE: &[Scenario] =
    &[
        Scenario::new("A Phyrexian Mite of Basilica Shepherd gives a poison counter")
            .battlefield(P0, &[names::PLAINS; 6])
            .hand(P0, &[SHEPHERD])
            .library(P0, &[names::PLAINS, names::PLAINS])
            .library(P1, &[names::SWAMP, names::SWAMP])
            .actions(&[
                ME.casts(SHEPHERD),
                Resolve,
                Resolve,
                ME.controls(MITE, 2),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MITE),
                ME.done_attacking(),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.player_counters(Poison, 1),
                THEM.life(19),
            ]),
    ];

/// Toxic 1 of the Mite that Mite Overseer's ability creates (CR 702.164c), which has +1/+0 on
/// its controller's turn.
const OVERSEER_MITE: &[Scenario] =
    &[
        Scenario::new("A Phyrexian Mite of Mite Overseer gives a poison counter")
            // It can't attack yet, so that turn 1 asks for no attack.
            .permanents(
                P0,
                &[
                    Permanent::new(OVERSEER).sick(),
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                ],
            )
            .library(P0, &[names::PLAINS, names::PLAINS])
            .library(P1, &[names::SWAMP, names::SWAMP])
            .actions(&[
                ME.activates(OVERSEER, 1),
                // {W/P} is paid with mana, not life.
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                ME.controls(MITE, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MITE),
                ME.done_attacking(),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.player_counters(Poison, 1),
                THEM.life(18),
            ]),
    ];

/// Toxic 1 of the Mite that Stinging Hivemaster leaves as it dies (CR 702.164c).
const HIVEMASTER_MITE: &[Scenario] =
    &[
        Scenario::new("The Phyrexian Mite of a dead Stinging Hivemaster gives a poison counter")
            .battlefield(P0, &[HIVEMASTER])
            .battlefield(P1, &[names::MOUNTAIN])
            .hand(P1, &[names::LIGHTNING_BOLT])
            .library(P0, &[names::SWAMP, names::SWAMP])
            .library(P1, &[names::MOUNTAIN, names::MOUNTAIN])
            .interaction(&[names::LIGHTNING_BOLT])
            .actions(&[
                THEM.casts(names::LIGHTNING_BOLT),
                THEM.targets(HIVEMASTER),
                ME.controls(MITE, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MITE),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.player_counters(Poison, 1),
                THEM.life(19),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TREASURE_TOKEN, TREASURE),
    (names::ADELINE_RESPLENDENT_CATHAR, ATTACKING),
    (names::DALKOVAN_PACKBEASTS, MOBILIZE),
    (names::FLAMERUSH_RIDER, ARRIVING_COPIES),
    (names::FRACTURED_IDENTITY, COPIES),
    (names::PARALLEL_LIVES, DOUBLED),
    (CHORUS, CHORUS_MITE),
    (SHEPHERD, SHEPHERD_MITE),
    (OVERSEER, OVERSEER_MITE),
    (HIVEMASTER, HIVEMASTER_MITE),
];
