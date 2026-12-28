//! A spell whose additional cost beholds an object and exiles it, and the permanent it becomes, which
//! returns the exiled card as it leaves the battlefield (see [CR 607.2q]).
//!
//! [CR 607.2q]: https://yawgatog.com/resources/magic-rules/#R6072q

use vellum_engine::DecisionKind;
use vellum_engine::TurnStep;
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

mod groups;

/// {3}{G}, a 6/6 Elf: "As an additional cost to cast this spell, behold an Elf and exile it."
const CHAMPIONS: &str = names::CHAMPIONS_OF_THE_PERFECT;
/// {G}{G}, a 2/3 Elf with no abilities.
const WARRIOR: &str = names::ELVISH_WARRIOR;
/// {G}, an Elf that taps for {G}.
const LLANOWAR: &str = names::LLANOWAR_ELVES;
const BEARS: &str = names::GRIZZLY_BEARS;
/// {U}: return target creature to its owner's hand.
const UNSUMMON: &str = names::UNSUMMON;
/// {2}{R}: gain control of target creature until end of turn.
const TREASON: &str = names::ACT_OF_TREASON;
const COUNTER: &str = names::COUNTERSPELL;
/// {W}: exile target creature you control, then return it to the battlefield.
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
/// {G}{U}: copy target creature spell you control.
const MAJOR: &str = names::DOUBLE_MAJOR;
/// A 1/1 Elf, which Dwynen's Elite creates.
const ELF_WARRIOR_TOKEN: &str = "Elf Warrior Token";
const ELITE: &str = names::DWYNENS_ELITE;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// Player 0's main phase with {3}{G} for Champions of the Perfect.
const MAIN: Scenario = Scenario::setup()
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[FOREST; 4])
    .library(P0, &[MOUNTAIN; 3]);

const BEHOLDS_AND_EXILES: &[Scenario] = &[
    MAIN.titled("An Elf card beheld in hand is exiled, and returns when Champions leaves")
        .interaction(&[WARRIOR, UNSUMMON])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, ISLAND])
        .hand(P0, &[CHAMPIONS, WARRIOR, UNSUMMON])
        .actions(&[
            ME.casts(CHAMPIONS),
            ME.has(Zone::Exile, WARRIOR, 1),
            Resolve,
            ME.controls(CHAMPIONS, 1),
            ME.has(Zone::Exile, WARRIOR, 1),
            ME.casts(UNSUMMON),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, WARRIOR, 1),
            ME.has(Zone::Hand, CHAMPIONS, 1),
        ]),
    MAIN.titled("Champions of the Perfect asks which Elf to exile, in hand or on the battlefield")
        .interaction(&[WARRIOR, LLANOWAR])
        .permanents(P0, &[Permanent::new(LLANOWAR).tapped()])
        .hand(P0, &[CHAMPIONS, WARRIOR])
        .actions(&[
            ME.casts(CHAMPIONS),
            ME.chooses(DecisionKind::ChooseObject, WARRIOR),
            ME.has(Zone::Exile, WARRIOR, 1),
            ME.controls(LLANOWAR, 1),
            Resolve,
            ME.controls(CHAMPIONS, 1),
        ]),
    Scenario::new("An Elf that made mana for Champions of the Perfect can still be exiled for it")
        .interaction(&[LLANOWAR])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[FOREST, FOREST, FOREST, LLANOWAR])
        .hand(P0, &[CHAMPIONS])
        .actions(&[
            ME.casts(CHAMPIONS),
            ME.tapped(FOREST, 3),
            ME.has(Zone::Exile, LLANOWAR, 1),
            Resolve,
            ME.controls(CHAMPIONS, 1),
        ]),
    MAIN.titled("An exiled Elf that another player owns returns to that player's hand")
        .interaction(&[WARRIOR, TREASON, UNSUMMON])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND,
            ],
        )
        .hand(P0, &[CHAMPIONS, TREASON, UNSUMMON])
        .battlefield(P1, &[WARRIOR])
        .actions(&[
            ME.casts(TREASON),
            Resolve,
            ME.controls(WARRIOR, 1),
            ME.casts(CHAMPIONS),
            THEM.has(Zone::Exile, WARRIOR, 1),
            Resolve,
            ME.casts(UNSUMMON),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, WARRIOR, 1),
            ME.has(Zone::Hand, WARRIOR, 0),
        ]),
    MAIN.titled("The Elf stays exiled when Champions of the Perfect is countered")
        .interaction(&[WARRIOR])
        .hand(P0, &[CHAMPIONS, WARRIOR])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(CHAMPIONS),
            THEM.casts(COUNTER),
            ME.has(Zone::Graveyard, CHAMPIONS, 1),
            ME.has(Zone::Exile, WARRIOR, 1),
        ]),
    MAIN.titled("Champions of the Perfect that is exiled and returned has no exiled Elf left")
        .interaction(&[WARRIOR, CLOUDSHIFT, UNSUMMON])
        .battlefield(
            P0,
            &[
                FOREST, PLAINS, PLAINS, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[CHAMPIONS, WARRIOR, CLOUDSHIFT, UNSUMMON])
        .actions(&[
            ME.casts(CHAMPIONS),
            Resolve,
            ME.casts(CLOUDSHIFT),
            Resolve,
            Resolve,
            ME.controls(CHAMPIONS, 1),
            ME.has(Zone::Hand, WARRIOR, 1),
            ME.casts(UNSUMMON),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, CHAMPIONS, 1),
            ME.has(Zone::Hand, WARRIOR, 1),
        ]),
    MAIN.titled("A token exiled for Champions of the Perfect never returns")
        .interaction(&[UNSUMMON, ELF_WARRIOR_TOKEN, ELITE])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, ISLAND])
        .permanents(
            P0,
            &[
                Permanent::token(ELF_WARRIOR_TOKEN),
                Permanent::token(ELF_WARRIOR_TOKEN),
            ],
        )
        .hand(P0, &[CHAMPIONS, UNSUMMON])
        .graveyard(P1, &[ELITE])
        .actions(&[
            ME.casts(CHAMPIONS),
            ME.controls(ELF_WARRIOR_TOKEN, 1),
            Resolve,
            ME.casts(UNSUMMON),
            ME.targets(CHAMPIONS),
            Resolve,
            Resolve,
            ME.controls(ELF_WARRIOR_TOKEN, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    MAIN.titled("A copy of Champions of the Perfect returns no Elf, and the original does")
        .interaction(&[WARRIOR, MAJOR, UNSUMMON])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                ISLAND,
            ],
        )
        .hand(P0, &[CHAMPIONS, WARRIOR, MAJOR, UNSUMMON, UNSUMMON])
        .actions(&[
            ME.casts(CHAMPIONS),
            ME.casts(MAJOR),
            Resolve,
            Resolve,
            ME.controls(CHAMPIONS, 1),
            ME.casts(UNSUMMON),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, WARRIOR, 1),
            Resolve,
            ME.controls(CHAMPIONS, 1),
            ME.casts(UNSUMMON),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, WARRIOR, 1),
        ]),
    MAIN.titled("Champions of the Perfect draws for a creature spell cast later, not for itself")
        .interaction(&[WARRIOR])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[CHAMPIONS, WARRIOR, BEARS])
        .actions(&[
            ME.casts(CHAMPIONS),
            Resolve,
            ME.has(Zone::Hand, MOUNTAIN, 0),
            ME.casts(BEARS),
            Resolve,
            ME.has(Zone::Hand, MOUNTAIN, 1),
        ]),
];

/// This module's scenarios by the card that has the cost, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CHAMPIONS, BEHOLDS_AND_EXILES),
    (groups::REUNION, groups::REUNITES),
    (groups::KINDLE, groups::KINDLES),
];
