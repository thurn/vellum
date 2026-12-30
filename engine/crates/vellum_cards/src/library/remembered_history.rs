//! What a permanent or a player remembers of earlier in the turn or the game: whom a permanent has
//! dealt damage to this game ([`vellum_card::PlayerDamage::ByThis`]), how often it regenerated
//! ([`vellum_card::Amount::TimesRegeneratedThisTurn`]), whether it was blocked, attacked last turn or
//! was dealt damage by what ([`vellum_card::PastFact`]), and who controlled the last spell that dealt a
//! player damage ([`vellum_card::PlayerDamage::ControlledLastSpell`]). And what a targeted creature
//! damages, which can't be regenerated and is exiled as it would die
//! ([`vellum_card::Filter::DEALT_DAMAGE_BY_TARGET`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;
use vellum_card_shared::props::Prop;

const FALLEN: &str = names::THE_FALLEN;
const VERMIN: &str = names::DISEASED_VERMIN;
const STARFISH: &str = names::SPINY_STARFISH;
const STARFISH_TOKEN: &str = "Starfish Token";
const DRUID: &str = names::FYNDHORN_DRUID;
const SLED: &str = names::GOBLIN_ROCK_SLED;
const ALBATROSS: &str = names::GIANT_ALBATROSS;
const SUFFOCATION: &str = names::SUFFOCATION;
const RUNESWORD: &str = names::RUNESWORD;

const BOLT: &str = names::LIGHTNING_BOLT;
const MURDER: &str = names::MURDER;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// A 3/3.
const GIANT: &str = names::HILL_GIANT;
/// A 0/4, which lives through the blocks and deals no damage.
const HATCHLING: &str = names::KRAKEN_HATCHLING;

const DRAWS: &[&str] = &[PLAINS, PLAINS, PLAINS, PLAINS];

/// `title`, with cards for both players to draw.
const fn game(title: &'static str) -> Scenario {
    Scenario::setup()
        .titled(title)
        .library(P0, DRAWS)
        .library(P1, DRAWS)
}

/// What a permanent has dealt damage to this game.
pub const DAMAGED_THIS_GAME: &[Scenario] = &[
    game("The Fallen damages an opponent it damaged on an earlier turn, once each upkeep")
        .battlefield(P0, &[FALLEN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FALLEN),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            advance_to(3, TurnStep::Draw),
            THEM.life(17),
            ME.life(20),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(5, TurnStep::Draw),
            THEM.life(16),
        ]),
    game("The Fallen forgets whom it damaged as it leaves the battlefield")
        .battlefield(P0, &[FALLEN, PLAINS])
        .hand(P0, &[CLOUDSHIFT])
        .interaction(&[CLOUDSHIFT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FALLEN),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(CLOUDSHIFT),
            Resolve,
            advance_to(3, TurnStep::Draw),
            THEM.life(18),
        ]),
];

/// A target that a permanent must have dealt damage to.
pub const ONLY_WHOM_IT_DAMAGED: &[Scenario] =
    &[
        game("Diseased Vermin has no target until it has dealt an opponent damage")
            .battlefield(P0, &[VERMIN])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::BeginningOfCombat),
                THEM.life(20),
                ME.passes(),
                ME.attacks_with(VERMIN),
                advance_to(5, TurnStep::Draw),
                THEM.life(18),
            ]),
    ];

/// How often a permanent regenerated this turn.
pub const REGENERATED_THIS_TURN: &[Scenario] =
    &[
        game("Spiny Starfish counts the shields it used, not those it was given")
            .battlefield(
                P0,
                &[
                    STARFISH, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
                ],
            )
            .hand(P0, &[MURDER, MURDER])
            .interaction(&[MURDER])
            .actions(&[
                ME.activates(STARFISH, 0),
                Resolve,
                ME.activates(STARFISH, 0),
                Resolve,
                ME.activates(STARFISH, 0),
                Resolve,
                ME.casts(MURDER),
                Resolve,
                ME.casts(MURDER),
                Resolve,
                ME.controls(STARFISH, 1),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(STARFISH_TOKEN, 2),
                advance_to(3, TurnStep::PrecombatMain),
                ME.controls(STARFISH_TOKEN, 2),
            ]),
    ];

/// Whether a creature was blocked this turn.
pub const WAS_BLOCKED: &[Scenario] = &[
    game("Fyndhorn Druid counts a block of a combat that is over")
        .battlefield(P0, &[DRUID, MOUNTAIN])
        .battlefield(P1, &[HATCHLING])
        .hand(P0, &[BOLT])
        .interaction(&[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(DRUID),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, HATCHLING),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(BOLT),
            ME.targets(DRUID),
            Resolve,
            stack(1),
            Resolve,
            ME.life(24),
        ]),
    game("Fyndhorn Druid that blocked was not blocked")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[DRUID])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GIANT),
            ME.chooses(DecisionKind::Blocker, DRUID),
            advance_to(2, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, DRUID, 1),
            ME.life(20),
        ]),
];

/// Whether a permanent attacked during a player's last turn.
pub const ATTACKED_LAST_TURN: &[Scenario] =
    &[
        game("Goblin Rock Sled stays tapped for one untap step after it attacked")
            .battlefield(P0, &[SLED])
            .battlefield(P1, &[MOUNTAIN])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SLED),
                advance_to(3, TurnStep::Draw),
                ME.tapped(SLED, 1),
                advance_to(5, TurnStep::Draw),
                ME.tapped(SLED, 0),
            ]),
    ];

/// What dealt a permanent damage this turn.
pub const DAMAGED_THIS_ONE: &[Scenario] = &[
    game("Giant Albatross destroys what killed it unless its controller pays 2 life")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ALBATROSS, ISLAND, ISLAND])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GIANT),
            ME.chooses(DecisionKind::Blocker, ALBATROSS),
            advance_to(2, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.yes(),
            THEM.no(),
            THEM.controls(GIANT, 0),
            THEM.life(20),
        ]),
    game("Giant Albatross spares what killed it for 2 life")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ALBATROSS, ISLAND, ISLAND])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GIANT),
            ME.chooses(DecisionKind::Blocker, ALBATROSS),
            advance_to(2, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.yes(),
            THEM.yes(),
            THEM.controls(GIANT, 1),
            THEM.life(18),
        ]),
];

/// The last spell that dealt a player damage this turn.
pub const LAST_SPELL_TO_DAMAGE: &[Scenario] =
    &[
        game("Suffocation damages whoever controlled the last red spell that damaged you")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[ISLAND, ISLAND])
            .hand(P0, &[SUFFOCATION])
            .battlefield(P1, &[MOUNTAIN])
            .hand(P1, &[BOLT])
            .interaction(&[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
                THEM.passes(),
                ME.casts(SUFFOCATION),
                THEM.life(16),
                advance_to(3, TurnStep::Draw),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];

/// What the target of a resolved ability deals damage to.
pub const DAMAGED_BY_THE_TARGET: &[Scenario] = &[
    game("Runesword exiles what the creature damages, which can't be regenerated")
        .battlefield(P0, &[GIANT, RUNESWORD, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[Prop::GreenCreature, PLAINS])
        .hand(P1, &[Prop::Regeneration])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.casts(Prop::Regeneration),
            THEM.targets(Prop::GreenCreature),
            ME.attacks_with(GIANT),
            ME.activates(RUNESWORD, 0),
            Resolve,
            ME.pt(GIANT, 5, 3),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Exile, Prop::GreenCreature, 1),
            ME.controls(RUNESWORD, 1),
        ]),
    game("Runesword is sacrificed as the creature leaves")
        .battlefield(
            P0,
            &[
                GIANT, RUNESWORD, PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[names::WALL_OF_STONE])
        .hand(P0, &[BOLT])
        .interaction(&[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.activates(RUNESWORD, 0),
            Resolve,
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, names::WALL_OF_STONE),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(BOLT),
            ME.targets(GIANT),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, RUNESWORD, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FALLEN, DAMAGED_THIS_GAME),
    (VERMIN, ONLY_WHOM_IT_DAMAGED),
    (STARFISH, REGENERATED_THIS_TURN),
    (DRUID, WAS_BLOCKED),
    (SLED, ATTACKED_LAST_TURN),
    (ALBATROSS, DAMAGED_THIS_ONE),
    (SUFFOCATION, LAST_SPELL_TO_DAMAGE),
    (RUNESWORD, DAMAGED_BY_THE_TARGET),
];
