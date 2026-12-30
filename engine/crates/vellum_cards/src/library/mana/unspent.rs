//! What becomes of unspent mana as a step or phase ends ([CR 500.5]): "Then any unspent mana left
//! in a player's mana pool empties." One rule turns the mana into another color instead, one keeps
//! it, one has the player lose life for it, and an "as long as" counts it. And what becomes of mana
//! that a player loses to an effect, which another then adds.
//!
//! [CR 500.5]: https://yawgatog.com/resources/magic-rules/#R5005

use vellum_engine::card::ManaColor;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const OZAI: &str = names::OZAI_THE_PHOENIX_KING;
const RITUAL: &str = names::DARK_RITUAL;
const KAI: &str = names::THE_LAST_AGNI_KAI;
const YURLOK: &str = names::YURLOK_OF_SCORCH_THRASH;
const DRAIN: &str = names::DRAIN_POWER;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;

/// "If you would lose unspent mana, that mana becomes red instead." ([CR 614.1a]): "Effects that
/// use the word "instead" are replacement effects." The black mana of a Dark Ritual cast in the
/// main phase is red from the next step on, and stays through combat into the second main phase.
/// The opponent has no such rule, so their mana is lost.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
pub const BECOMES_ANOTHER_COLOR: &[Scenario] = &[
    Scenario::new("Black mana becomes red instead of being lost as each step ends")
        .interaction(&[RITUAL])
        .battlefield(P0, &[OZAI, names::SWAMP])
        .hand(P0, &[RITUAL])
        .actions(&[
            ME.casts(RITUAL),
            Resolve,
            ME.mana(ManaColor::Black, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.mana(ManaColor::Black, 0),
            ME.mana(ManaColor::Red, 3),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.mana(ManaColor::Red, 3),
        ]),
    Scenario::new("An opponent's unspent mana is still lost")
        .interaction(&[RITUAL])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[OZAI])
        .battlefield(P1, &[names::SWAMP])
        .hand(P1, &[RITUAL])
        .actions(&[
            THEM.casts(RITUAL),
            Resolve,
            THEM.mana(ManaColor::Black, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.mana(ManaColor::Black, 0),
            THEM.mana(ManaColor::Red, 0),
        ]),
];

/// "Ozai has flying and indestructible as long as you have six or more unspent mana." With six
/// floating, a Murder of him destroys nothing. With three, it does.
pub const COUNTED: &[Scenario] = &[
    Scenario::new("Six unspent mana makes Ozai indestructible")
        .interaction(&[RITUAL, names::MURDER])
        .battlefield(P0, &[OZAI, names::SWAMP, names::SWAMP])
        .hand(P0, &[RITUAL, RITUAL])
        .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P1, &[names::MURDER])
        .actions(&[
            ME.casts(RITUAL),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.mana(ManaColor::Red, 3),
            ME.casts(RITUAL),
            Resolve,
            ME.mana(ManaColor::Black, 3),
            ME.passes(),
            THEM.casts(names::MURDER),
            stack(0),
            THEM.has(Zone::Graveyard, names::MURDER, 1),
            ME.controls(OZAI, 1),
        ]),
    Scenario::new("Three unspent mana doesn't make Ozai indestructible")
        .interaction(&[RITUAL, names::MURDER])
        .battlefield(P0, &[OZAI, names::SWAMP])
        .hand(P0, &[RITUAL])
        .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P1, &[names::MURDER])
        .actions(&[
            ME.casts(RITUAL),
            Resolve,
            ME.passes(),
            THEM.casts(names::MURDER),
            stack(0),
            ME.has(Zone::Graveyard, OZAI, 1),
        ]),
];

/// "Until end of turn, you don't lose unspent red mana as steps and phases end." The red mana
/// that the excess damage of a fight adds is still there in the end step, and gone in the next
/// turn. A Dark Ritual's black mana is lost as usual.
pub const KEPT: &[Scenario] =
    &[
        Scenario::new("Red mana isn't lost until end of turn, and black mana is")
            .interaction(&[RITUAL])
            .battlefield(
                P0,
                &[names::AIR_ELEMENTAL, names::MOUNTAIN, names::MOUNTAIN],
            )
            .permanents(P0, &[Permanent::new(names::SWAMP)])
            .hand(P0, &[KAI, RITUAL])
            .battlefield(P1, &[props::GREEN_CREATURE.card])
            .actions(&[
                ME.casts(KAI),
                Resolve,
                THEM.has(Zone::Graveyard, props::GREEN_CREATURE.card, 1),
                ME.mana(ManaColor::Red, 2),
                ME.casts(RITUAL),
                Resolve,
                ME.mana(ManaColor::Black, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                ME.mana(ManaColor::Red, 2),
                ME.mana(ManaColor::Black, 0),
                advance_to(2, TurnStep::Upkeep),
                ME.mana(ManaColor::Red, 0),
            ]),
    ];

/// "A player losing unspent mana causes that player to lose that much life." as a step ends: each player
/// for their own, and once however many permanents say so.
pub const LOST_FOR_LIFE: &[Scenario] = &[
    Scenario::new("A player loses life for the unspent mana that a step empties")
        .interaction(&[RITUAL])
        .battlefield(P0, &[YURLOK, SWAMP])
        .hand(P0, &[RITUAL])
        .actions(&[
            ME.casts(RITUAL),
            Resolve,
            ME.mana(ManaColor::Black, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.mana(ManaColor::Black, 0),
            ME.life(17),
            THEM.life(20),
        ]),
    Scenario::new(
        "An opponent loses life for their own unspent mana, once for two of the permanent",
    )
    .interaction(&[RITUAL])
    .at(1, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[YURLOK])
    .battlefield(P1, &[YURLOK, SWAMP])
    .hand(P1, &[RITUAL])
    .actions(&[
        THEM.casts(RITUAL),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        THEM.life(17),
        ME.life(20),
    ]),
    Scenario::new("Mana that becomes red instead of being lost costs no life")
        .interaction(&[RITUAL, OZAI])
        .battlefield(P0, &[YURLOK, OZAI, SWAMP])
        .hand(P0, &[RITUAL])
        .actions(&[
            ME.casts(RITUAL),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.mana(ManaColor::Red, 3),
            ME.life(20),
        ]),
];

/// "Target player activates a mana ability of each land they control. Then that player loses all
/// unspent mana and you add the mana lost this way."
pub const TAKEN: &[Scenario] = &[
    Scenario::new("The mana of an opponent's untapped lands is yours")
        .battlefield(P0, &[ISLAND, ISLAND])
        .permanents(
            P1,
            &[
                Permanent::new(SWAMP),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::FOREST).tapped(),
            ],
        )
        .hand(P0, &[DRAIN])
        .actions(&[
            ME.casts(DRAIN),
            ME.targets_player(THEM),
            Resolve,
            ME.mana(ManaColor::Black, 1),
            ME.mana(ManaColor::Red, 1),
            ME.mana(ManaColor::Green, 0),
            THEM.mana(ManaColor::Black, 0),
            THEM.tapped(SWAMP, 1),
            THEM.tapped(names::MOUNTAIN, 1),
        ]),
    Scenario::new("The player says which mana their land with two abilities makes")
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP, props::NONBASIC_LAND.card])
        .hand(P0, &[DRAIN, props::EQUIPMENT.card])
        .actions(&[
            ME.casts(DRAIN),
            ME.targets_player(THEM),
            Resolve,
            THEM.chooses(DecisionKind::ChooseObject, props::NONBASIC_LAND.card),
            ME.mana(ManaColor::Black, 1),
            ME.mana(ManaColor::White, 1),
            ME.mana(ManaColor::Blue, 0),
        ]),
    Scenario::new("A player who loses mana to another loses life for it")
        .interaction(&[YURLOK])
        .battlefield(P0, &[ISLAND, ISLAND, YURLOK])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P0, &[DRAIN])
        .actions(&[
            ME.casts(DRAIN),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.life(20),
            ME.mana(ManaColor::Black, 2),
        ]),
];
