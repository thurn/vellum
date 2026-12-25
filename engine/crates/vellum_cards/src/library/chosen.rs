//! Values a player chooses: as an effect that uses them resolves, and as a permanent enters
//! whose abilities then read them back
//! ([CR 607.2d]): "If an object has an ability printed on it that causes a player to 'choose a
//! [value]' and an ability printed on it that refers to 'the chosen [value],' ... those
//! abilities are linked."
//!
//! [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d

use vellum_card::{Colors, CounterKind};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Permanent, Resolve, THEM, advance_to};

use crate::names;

const DOLL: &str = names::STUFFY_DOLL;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Stuffy Doll chooses the opponent as it enters, and its "{T}: This creature deals 1 damage
/// to itself." makes its trigger deal that 1 damage to the chosen player on its controller's
/// next turn. It is indestructible, so it stays.
pub const CHOSEN_PLAYER: &[Scenario] =
    &[
        Scenario::new("Stuffy Doll chooses the opponent and its tap deals 1 damage to them")
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[DOLL])
            .actions(&[
                ME.casts(DOLL),
                Resolve,
                ME.chooses_player(THEM),
                ME.has(Zone::Battlefield, DOLL, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(DOLL, 2),
                Resolve,
                Resolve,
                THEM.life(19),
                ME.life(20),
                ME.has(Zone::Battlefield, DOLL, 1),
            ]),
    ];

const GRUMGULLY: &str = names::GRUMGULLY_THE_GENEROUS;
const RAGING_GOBLIN: &str = names::RAGING_GOBLIN;
const MOTHER: &str = names::MOTHER_OF_RUNES;
const FERTILE: &str = names::FERTILE_IMAGINATION;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;

/// Grumgully, the Generous gives each other non-Human creature its controller casts an
/// additional +1/+1 counter as it enters: a Goblin gets one, and a Human none.
pub const OTHERS_ENTER_WITH_COUNTERS: &[Scenario] =
    &[
        Scenario::new("Grumgully gives an entering Goblin a +1/+1 counter and a Human none")
            .interaction(&[MOTHER])
            .battlefield(P0, &[GRUMGULLY, MOUNTAIN, PLAINS])
            .hand(P0, &[RAGING_GOBLIN, MOTHER])
            .actions(&[
                ME.casts(RAGING_GOBLIN),
                Resolve,
                ME.counters(RAGING_GOBLIN, CounterKind::PlusOne, 1),
                ME.pt(RAGING_GOBLIN, 2, 2),
                ME.casts(MOTHER),
                Resolve,
                ME.counters(MOTHER, CounterKind::PlusOne, 0),
                ME.counters(GRUMGULLY, CounterKind::PlusOne, 0),
            ]),
    ];

/// Fertile Imagination choosing creature against a hand of two creatures and a land creates
/// two Saprolings for each creature card revealed: four.
pub const CHOSEN_CARD_TYPE: &[Scenario] =
    &[
        Scenario::new("Fertile Imagination naming creature makes two Saprolings per creature card")
            .interaction(&[MOTHER])
            .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
            .hand(P0, &[FERTILE])
            .hand(P1, &[RAGING_GOBLIN, MOTHER, PLAINS])
            .actions(&[
                ME.casts(FERTILE),
                Resolve,
                ME.chooses_named("Creature"),
                ME.controls("Saproling Token", 4),
                THEM.has(Zone::Hand, PLAINS, 1),
                ME.has(Zone::Graveyard, FERTILE, 1),
            ]),
    ];

const AUTOMATON: &str = names::ADAPTIVE_AUTOMATON;
const MIRAGE: &str = names::CONVINCING_MIRAGE;
const BANNER: &str = names::HERALDIC_BANNER;
const EXPEL: &str = names::EXPEL_THE_INTERLOPERS;
const TALION: &str = names::TALION_THE_KINDLY_LORD;
const COPTER: &str = names::SMUGGLERS_COPTER;
const TARMOGOYF: &str = names::TARMOGOYF;
const BLAZE: &str = names::BLAZE;
const CLONE: &str = names::CLONE;
const MIRAGE_MIRROR: &str = names::MIRAGE_MIRROR;
const TWINCAST: &str = names::TWINCAST;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const VOLCANIC: &str = names::VOLCANIC_ISLAND;
const BOLT: &str = names::LIGHTNING_BOLT;

/// Adaptive Automaton chooses Goblin, becomes a Goblin itself without buffing itself, and
/// gives another Goblin you control +1/+1 while leaving a non-Goblin unchanged.
pub const CHOSEN_CREATURE_TYPE: &[Scenario] =
    &[
        Scenario::new("Adaptive Automaton becomes the chosen type and buffs other creatures of it")
            .interaction(&[RAGING_GOBLIN, MOTHER])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, RAGING_GOBLIN, MOTHER])
            .hand(P0, &[AUTOMATON])
            .actions(&[
                ME.casts(AUTOMATON),
                Resolve,
                ME.chooses_named("Goblin"),
                ME.pt(AUTOMATON, 2, 2),
                ME.pt(RAGING_GOBLIN, 2, 2),
                ME.pt(MOTHER, 1, 1),
            ]),
    ];

/// Convincing Mirage enchants Volcanic Island and chooses Plains, turning it into a Plains
/// that taps for {W} to cast Mother of Runes.
pub const CHOSEN_BASIC_LAND_TYPE: &[Scenario] =
    &[
        Scenario::new("Convincing Mirage turns Volcanic Island into a Plains that taps for white")
            .interaction(&[VOLCANIC, MOTHER])
            .battlefield(P0, &[ISLAND, ISLAND, VOLCANIC])
            .hand(P0, &[MIRAGE, MOTHER])
            .actions(&[
                ME.casts(MIRAGE),
                ME.targets(VOLCANIC),
                Resolve,
                ME.chooses_named("Plains"),
                ME.casts(MOTHER),
                Resolve,
                ME.controls(MOTHER, 1),
            ]),
    ];

/// Heraldic Banner chooses red, buffs red creatures you control by +1/+0, and taps for {R}
/// to cast Lightning Bolt.
pub const CHOSEN_COLOR_MANA: &[Scenario] =
    &[
        Scenario::new(
            "Heraldic Banner buffs creatures of the chosen color and taps for that color",
        )
        .interaction(&[RAGING_GOBLIN, MOTHER, BOLT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, RAGING_GOBLIN, MOTHER])
        .hand(P0, &[BANNER, BOLT])
        .actions(&[
            ME.casts(BANNER),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.pt(RAGING_GOBLIN, 2, 1),
            ME.pt(MOTHER, 1, 1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    ];

/// Expel the Interlopers chooses a number between 0 and 10 as it resolves and destroys every
/// creature with power at least that number while leaving smaller creatures alone.
pub const CHOSEN_NUMBER_RESOLUTION: &[Scenario] =
    &[
        Scenario::new("Expel the Interlopers choosing 3 destroys a 3/3 and spares a 1/1")
            .interaction(&[GRUMGULLY, RAGING_GOBLIN])
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, RAGING_GOBLIN])
            .battlefield(P1, &[GRUMGULLY])
            .hand(P0, &[EXPEL])
            .actions(&[
                ME.casts(EXPEL),
                Resolve,
                ME.chooses_number(3),
                ME.controls(RAGING_GOBLIN, 1),
                THEM.controls(GRUMGULLY, 0),
                THEM.has(Zone::Graveyard, GRUMGULLY, 1),
            ]),
    ];

/// Talion, the Kindly Lord chooses a number between 1 and 10 as it enters and triggers once
/// when an opponent casts a spell with mana value, power, or toughness equal to that number,
/// including Vehicle spells, spells with X on the stack, and creatures whose power and
/// toughness are defined by a characteristic-defining ability. Noncreature spells have no
/// power or toughness, spell copies that aren't cast don't trigger it, a Clone entering as a
/// copy chooses its own number, and a permanent becoming a copy on the battlefield has none.
pub const CHOSEN_NUMBER_ENTERING: &[Scenario] = &[
    Scenario::new("Talion triggers once on a Vehicle spell, on X=2 Blaze, and not on Bolt")
        .interaction(&[COPTER, BLAZE, BOLT])
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP])
        .battlefield(
            P1,
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[TALION])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .hand(P1, &[COPTER, BOLT, BLAZE])
        .actions(&[
            ME.casts(TALION),
            Resolve,
            ME.chooses_number(3),
            advance_to(2, TurnStep::PrecombatMain),
            // Smuggler's Copter is MV 2, 3/3 Vehicle: matches power and toughness, triggers once.
            THEM.casts(COPTER),
            Resolve,
            Resolve,
            THEM.life(18),
            ME.has_cards(Zone::Hand, 1),
            // Lightning Bolt is MV 1 instant: no P/T, does not match 3.
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            THEM.life(18),
            ME.life(17),
            ME.has_cards(Zone::Hand, 1),
            // Blaze for X=2 has mana value 3 on the stack (CR 202.3e): triggers once.
            THEM.casts(BLAZE),
            THEM.x(2),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            THEM.life(16),
            ME.life(15),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Talion triggers on a creature spell whose defined toughness equals the number")
        .interaction(&[TARMOGOYF, BOLT])
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP])
        .battlefield(P1, &[FOREST, FOREST])
        .graveyard(P1, &[BOLT, PLAINS])
        .hand(P0, &[TALION])
        .library(P0, &[PLAINS, PLAINS])
        .hand(P1, &[TARMOGOYF])
        .actions(&[
            ME.casts(TALION),
            Resolve,
            ME.chooses_number(3),
            advance_to(2, TurnStep::PrecombatMain),
            // Two card types in graveyards (instant, land) => Tarmogoyf is 2/3 on the stack.
            THEM.casts(TARMOGOYF),
            Resolve,
            Resolve,
            THEM.life(18),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Talion does not trigger on an uncast spell copy from Twincast")
        .interaction(&[TWINCAST, BOLT])
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP])
        .battlefield(P1, &[MOUNTAIN, ISLAND, ISLAND])
        .hand(P0, &[TALION])
        .library(P0, &[PLAINS, PLAINS])
        .hand(P1, &[BOLT, TWINCAST])
        .actions(&[
            ME.casts(TALION),
            Resolve,
            ME.chooses_number(1),
            advance_to(2, TurnStep::PrecombatMain),
            // Bolt (MV 1) triggers Talion once; Twincast (MV 2) does not; copy of Bolt is not cast.
            // Bolt is the only instant/sorcery on the stack, so Twincast targets it automatically.
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            THEM.casts(TWINCAST),
            Resolve,
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            Resolve,
            THEM.life(18),
            ME.life(14),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Clone entering as Talion chooses its own number and triggers on it")
        .interaction(&[CLONE, BOLT])
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP, MOUNTAIN])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[TALION, BOLT])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .hand(P1, &[CLONE])
        .actions(&[
            ME.casts(TALION),
            Resolve,
            ME.chooses_number(5),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(CLONE),
            Resolve,
            THEM.picks_up_to(TALION),
            THEM.chooses_number(1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.life(18),
            THEM.life(17),
        ]),
    Scenario::new("A permanent becoming a copy of Talion on the battlefield has no chosen number")
        .interaction(&[MIRAGE_MIRROR, BOLT])
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ISLAND, ISLAND, MIRAGE_MIRROR])
        .hand(P0, &[TALION, BOLT, BOLT])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(TALION),
            Resolve,
            ME.chooses_number(1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.activates(MIRAGE_MIRROR, 0),
            THEM.targets(TALION),
            Resolve,
            THEM.passes(),
            // P0 casts Bolt (MV 1): Mirage Mirror as Talion did not choose 1 as it entered,
            // so it has no chosen number and does not trigger.
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.life(20),
            THEM.life(17),
        ]),
];

const TOMB: &str = names::ALCHORS_TOMB;

/// Alchor's Tomb makes a permanent the color chosen as its ability resolves (see [CR 608.2d]).
/// The effect keeps that color, so the color chosen two turns later for another permanent
/// leaves the first one as it is.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub const COLOR_CHOSEN_ON_RESOLUTION: &[Scenario] =
    &[
        Scenario::new("A color Alchor's Tomb chose stays when it chooses another color")
            .interaction(&[RAGING_GOBLIN, MOTHER])
            .battlefield(P0, &[TOMB, ISLAND, ISLAND])
            .permanents(
                P0,
                &[
                    Permanent::new(RAGING_GOBLIN).tapped(),
                    Permanent::new(MOTHER).tapped(),
                ],
            )
            .actions(&[
                ME.activates(TOMB, 0),
                ME.targets(RAGING_GOBLIN),
                Resolve,
                ME.chooses_color(Colors::BLUE),
                ME.colored(Zone::Battlefield, RAGING_GOBLIN, Colors::BLUE),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(TOMB, 0),
                ME.targets(MOTHER),
                Resolve,
                ME.chooses_color(Colors::RED),
                ME.colored(Zone::Battlefield, MOTHER, Colors::RED),
                ME.colored(Zone::Battlefield, RAGING_GOBLIN, Colors::BLUE),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::STUFFY_DOLL, CHOSEN_PLAYER),
    (names::GRUMGULLY_THE_GENEROUS, OTHERS_ENTER_WITH_COUNTERS),
    (names::FERTILE_IMAGINATION, CHOSEN_CARD_TYPE),
    (names::ADAPTIVE_AUTOMATON, CHOSEN_CREATURE_TYPE),
    (names::CONVINCING_MIRAGE, CHOSEN_BASIC_LAND_TYPE),
    (names::HERALDIC_BANNER, CHOSEN_COLOR_MANA),
    (names::EXPEL_THE_INTERLOPERS, CHOSEN_NUMBER_RESOLUTION),
    (names::TALION_THE_KINDLY_LORD, CHOSEN_NUMBER_ENTERING),
    (names::ALCHORS_TOMB, COLOR_CHOSEN_ON_RESOLUTION),
];
