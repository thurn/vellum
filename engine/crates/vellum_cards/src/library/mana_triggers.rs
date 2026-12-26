//! Triggered mana additions (`Added::AnyColor`) and non-mana "is tapped for mana" triggers
//! (`TriggerEvent::TappedForMana`, CR 106.12a, CR 605.1b, CR 605.5a), and mana in a combination of
//! colors that an attack adds and its player keeps (`Effect::AddManaKeptInColors`).

use vellum_engine::card::{Colors, ManaColor};
use vellum_engine::state::Zone;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::names;

pub const FERTILE_GROUND: &str = names::FERTILE_GROUND;
pub const BURNING_EARTH: &str = names::BURNING_EARTH;
const RADHA: &str = names::GRAND_WARLORD_RADHA;

/// Fertile Ground adds an additional mana of any color when the enchanted land is tapped for
/// mana, so one enchanted Forest pays for a red spell and leaves {G} floating for a green spell.
pub const ANY_COLOR: &[Scenario] =
    &[
        Scenario::new("Fertile Ground on Forest pays for Lightning Bolt and Llanowar Elves")
            .interaction(&[names::LIGHTNING_BOLT, names::LLANOWAR_ELVES])
            .battlefield(P0, &[names::FOREST, names::PLAINS])
            .hand(
                P0,
                &[FERTILE_GROUND, names::LIGHTNING_BOLT, names::LLANOWAR_ELVES],
            )
            .library(P0, &[names::PLAINS; 3])
            .library(P1, &[names::PLAINS; 3])
            .actions(&[
                ME.casts(FERTILE_GROUND),
                ME.targets(names::FOREST),
                Resolve,
                ME.has(Zone::Battlefield, FERTILE_GROUND, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.casts(names::LLANOWAR_ELVES),
                Resolve,
                ME.controls(names::LLANOWAR_ELVES, 1),
                ME.tapped(names::FOREST, 1),
                ME.tapped(names::PLAINS, 0),
                ME.mana(ManaColor::Green, 0),
            ]),
    ];

/// Burning Earth triggers when a player taps a nonbasic land for mana (putting its trigger on
/// the stack above the spell being cast) and ignores basic lands.
pub const TAPPED_FOR_MANA: &[Scenario] = &[
    Scenario::new("Burning Earth deals 1 when Tundra is tapped for Swords to Plowshares")
        .interaction(&[names::SWORDS_TO_PLOWSHARES])
        .battlefield(P0, &[BURNING_EARTH, names::TUNDRA])
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .hand(P0, &[names::SWORDS_TO_PLOWSHARES])
        .actions(&[
            ME.casts(names::SWORDS_TO_PLOWSHARES),
            stack(2),
            Resolve,
            ME.life(19),
            Resolve,
            THEM.has(Zone::Exile, names::GRIZZLY_BEARS, 1),
        ]),
    Scenario::new("Burning Earth ignores a basic Plains tapped for Swords to Plowshares")
        .interaction(&[names::SWORDS_TO_PLOWSHARES])
        .battlefield(P0, &[BURNING_EARTH, names::PLAINS])
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .hand(P0, &[names::SWORDS_TO_PLOWSHARES])
        .actions(&[
            ME.casts(names::SWORDS_TO_PLOWSHARES),
            stack(1),
            Resolve,
            ME.life(20),
            THEM.has(Zone::Exile, names::GRIZZLY_BEARS, 1),
        ]),
];

/// "Add that much mana in any combination of {R} and/or {G}. Until end of turn, you don't lose this
/// mana as steps and phases end" ([`vellum_card::Effect::AddManaKeptInColors`]): one mana for each
/// creature declared, chosen one at a time as the ability resolves (see CR 608.2d), and kept until
/// the turn ends.
pub const KEPT_IN_COLORS: &[Scenario] = &[
    Scenario::new("Grand Warlord Radha's red and green mana lasts until end of turn")
        .interaction(&[names::LLANOWAR_ELVES])
        .battlefield(P0, &[RADHA, names::GRIZZLY_BEARS])
        .hand(P0, &[names::LLANOWAR_ELVES])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RADHA),
            ME.attacks_with(names::GRIZZLY_BEARS),
            stack(1),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::GREEN),
            ME.mana(ManaColor::Red, 1),
            ME.mana(ManaColor::Green, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(names::LLANOWAR_ELVES),
            Resolve,
            ME.controls(names::LLANOWAR_ELVES, 1),
            ME.mana(ManaColor::Green, 0),
            ME.mana(ManaColor::Red, 1),
            advance_to(1, TurnStep::End),
            ME.mana(ManaColor::Red, 1),
            advance_to(2, TurnStep::Upkeep),
            ME.mana(ManaColor::Red, 0),
        ]),
    Scenario::new("Grand Warlord Radha adds only red mana, then only green in a later combat")
        .battlefield(P0, &[RADHA, names::GRIZZLY_BEARS])
        .library(P0, &[names::PLAINS; 3])
        .library(P1, &[names::PLAINS; 3])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RADHA),
            ME.attacks_with(names::GRIZZLY_BEARS),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::RED),
            advance_to(1, TurnStep::PostcombatMain),
            ME.mana(ManaColor::Red, 2),
            ME.mana(ManaColor::Green, 0),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.mana(ManaColor::Red, 0),
            ME.passes(),
            ME.attacks_with(RADHA),
            ME.attacks_with(names::GRIZZLY_BEARS),
            Resolve,
            ME.chooses_color(Colors::GREEN),
            ME.chooses_color(Colors::GREEN),
            advance_to(3, TurnStep::PostcombatMain),
            ME.mana(ManaColor::Red, 0),
            ME.mana(ManaColor::Green, 2),
        ]),
    Scenario::new("Grand Warlord Radha counts an attacker that dies before her ability resolves")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[RADHA, names::GRIZZLY_BEARS])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[names::LIGHTNING_BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(RADHA),
            ME.attacks_with(names::GRIZZLY_BEARS),
            THEM.casts(names::LIGHTNING_BOLT),
            THEM.targets(names::GRIZZLY_BEARS),
            Resolve,
            ME.has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
            Resolve,
            ME.chooses_color(Colors::GREEN),
            ME.chooses_color(Colors::RED),
            advance_to(1, TurnStep::PostcombatMain),
            ME.mana(ManaColor::Red, 1),
            ME.mana(ManaColor::Green, 1),
        ]),
    // CR 603.2c: "An ability triggers only once each time its trigger event occurs." One
    // declaration is one event, however many players it attacks.
    POD.titled("Grand Warlord Radha triggers once for an attack on two players")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[RADHA, names::GRIZZLY_BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(RADHA),
            attacks(Player(P0), Player(P1)),
            Player(P0).attacks_with(names::GRIZZLY_BEARS),
            attacks(Player(P0), Player(P2)),
            stack(1),
            Resolve,
            Player(P0).chooses_color(Colors::RED),
            Player(P0).chooses_color(Colors::GREEN),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P0).mana(ManaColor::Red, 1),
            Player(P0).mana(ManaColor::Green, 1),
        ]),
];

const SARKHAN: &str = names::SARKHAN_FIREBLOOD;
const HATCHLING: &str = names::DRAGON_HATCHLING;

/// Sarkhan's "Add two mana in any combination of colors. Spend this mana only to cast Dragon
/// spells." is a loyalty ability, so it is no mana ability ([CR 605.1a]): it uses the stack, its
/// colors are chosen as it resolves, and each mana keeps the restriction ([CR 106.6]).
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
/// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
pub const LOYALTY_MANA: &[Scenario] = &[
    Scenario::new("Sarkhan's red and blue mana pay for a Dragon spell")
        .interaction(&[HATCHLING])
        .battlefield(P0, &[SARKHAN])
        .hand(P0, &[HATCHLING, names::GRIZZLY_BEARS])
        .actions(&[
            ME.activates(SARKHAN, 1),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::BLUE),
            ME.mana(ManaColor::Red, 1),
            ME.mana(ManaColor::Blue, 1),
            ME.can_activate(SARKHAN, false),
            ME.casts(HATCHLING),
            Resolve,
            ME.controls(HATCHLING, 1),
        ]),
    Scenario::new("Sarkhan's two green mana pay for no spell that is not a Dragon")
        .battlefield(P0, &[SARKHAN])
        .hand(P0, &[names::GRIZZLY_BEARS, names::FOREST])
        .actions(&[
            ME.activates(SARKHAN, 1),
            Resolve,
            ME.chooses_color(Colors::GREEN),
            ME.chooses_color(Colors::GREEN),
            ME.mana(ManaColor::Green, 2),
            // Passing or the Forest: the Bears are no Dragon, and Sarkhan was used this turn.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("Sarkhan's mana ability waits on the stack for a response")
        .interaction(&[names::SHOCK, HATCHLING])
        .battlefield(P0, &[SARKHAN])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P0, &[HATCHLING])
        .hand(P1, &[names::SHOCK])
        .actions(&[
            ME.activates(SARKHAN, 1),
            stack(1),
            ME.mana(ManaColor::Red, 0),
            THEM.casts(names::SHOCK),
            THEM.targets(SARKHAN),
            // Shock resolves first, and the ability then asks for its colors.
            ME.has_loyalty(SARKHAN, 2),
            ME.mana(ManaColor::Red, 0),
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::RED),
            ME.mana(ManaColor::Red, 2),
            ME.can_activate(SARKHAN, false),
            ME.casts(HATCHLING),
            Resolve,
            ME.controls(HATCHLING, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::FERTILE_GROUND, ANY_COLOR),
    (names::BURNING_EARTH, TAPPED_FOR_MANA),
    (RADHA, KEPT_IN_COLORS),
    (SARKHAN, LOYALTY_MANA),
];
