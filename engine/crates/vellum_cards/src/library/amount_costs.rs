//! Costs whose amount the game says, costs that exile the permanent they are on, and shares of
//! what a player has or looks at.

use vellum_engine::card::{Colors, ManaColor};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const LEVIATHAN: &str = names::SWALLOWED_BY_LEVIATHAN;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const SPIRIT: &str = props::FLIER.card;
const ELK: &str = props::VANILLA.card;
const REMOVAL: &str = props::REMOVAL.card;

/// Player 0 casts Ornithopter with `lands`, and player 1 answers with Swallowed by Leviathan with
/// one card in the graveyard.
const fn swallowed(name: &'static str, lands: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, lands)
        .hand(P0, &[THOPTER])
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P1, &[LEVIATHAN])
        .graveyard(P1, &[names::FOREST])
        .library(P1, &[names::PLAINS, names::SWAMP, names::ISLAND])
}

/// "Counter the chosen spell unless its controller pays {1} for each card in your graveyard" is
/// counted after the surveil before it ([CR 608.2c]): "The controller of the spell or ability
/// follows its instructions in the order written." The spell itself is still on the stack.
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
pub const GENERIC_FOR: &[Scenario] = &[
    swallowed(
        "The surveiled cards count for the mana that keeps a spell",
        &[names::ISLAND; 3],
    )
    .actions(&[
        ME.casts(THOPTER),
        THEM.casts(LEVIATHAN),
        THEM.picks_up_to(names::PLAINS),
        THEM.picks_up_to(names::SWAMP),
        ME.yes(),
        ME.tapped(names::ISLAND, 3),
        stack(1),
        Resolve,
        ME.controls(THOPTER, 1),
        THEM.has_cards(Zone::Graveyard, 4),
    ]),
    swallowed(
        "A player who can't pay for every card in the graveyard isn't asked",
        &[names::ISLAND; 2],
    )
    .actions(&[
        ME.casts(THOPTER),
        THEM.casts(LEVIATHAN),
        THEM.picks_up_to(names::PLAINS),
        THEM.picks_up_to(names::SWAMP),
        stack(0),
        ME.tapped(names::ISLAND, 0),
        ME.has(Zone::Graveyard, THOPTER, 1),
    ]),
    swallowed(
        "Cards kept on top of the library cost nothing",
        &[names::ISLAND; 2],
    )
    .actions(&[
        ME.casts(THOPTER),
        THEM.casts(LEVIATHAN),
        THEM.done_picking(),
        THEM.picks(names::PLAINS),
        ME.yes(),
        ME.tapped(names::ISLAND, 1),
        Resolve,
        ME.controls(THOPTER, 1),
    ]),
];

/// Player 0 casts Ornithopter with two Islands, and player 1 answers with Syncopate for X.
const fn syncopated(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[names::ISLAND; 2])
        .hand(P0, &[THOPTER])
        .battlefield(P1, &[names::ISLAND; 4])
        .hand(P1, &[names::SYNCOPATE])
}

/// "Unless its controller pays {X}" asks for the X announced ([CR 107.3a]): "While a spell is on
/// the stack, any X in its mana cost ... equals the announced value."
///
/// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
pub const UNLESS_X: &[Scenario] = &[
    syncopated("Paying the X of Syncopate keeps the spell").actions(&[
        ME.casts(THOPTER),
        THEM.casts(names::SYNCOPATE),
        THEM.x(2),
        ME.yes(),
        ME.tapped(names::ISLAND, 2),
        stack(1),
        Resolve,
        ME.controls(THOPTER, 1),
    ]),
    syncopated("Declining to pay the X of Syncopate exiles the spell").actions(&[
        ME.casts(THOPTER),
        THEM.casts(names::SYNCOPATE),
        THEM.x(2),
        ME.no(),
        ME.has(Zone::Exile, THOPTER, 1),
    ]),
    syncopated("A larger X than the player's lands can pay asks nothing").actions(&[
        ME.casts(THOPTER),
        THEM.casts(names::SYNCOPATE),
        THEM.x(3),
        stack(0),
        ME.tapped(names::ISLAND, 0),
        ME.has(Zone::Exile, THOPTER, 1),
    ]),
];

/// "Exile this artifact" as a cost of an ability activated on the battlefield: it is paid with
/// the rest of the cost as the ability is activated ([CR 602.2b]), and the ability does what it
/// says without its source.
///
/// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
pub const EXILE_THIS: &[Scenario] = &[
    Scenario::new("Phoenix Down is exiled as its ability is activated")
        .battlefield(P0, &[names::PHOENIX_DOWN, names::PLAINS, names::PLAINS])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.activates(names::PHOENIX_DOWN, 0),
            stack(1),
            ME.has(Zone::Exile, names::PHOENIX_DOWN, 1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(BEARS, 1),
        ]),
    Scenario::new("Phoenix Down exiles a Spirit")
        .battlefield(P0, &[names::PHOENIX_DOWN, names::PLAINS, names::PLAINS])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[SPIRIT])
        .actions(&[
            ME.activates(names::PHOENIX_DOWN, 0),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            THEM.has(Zone::Exile, SPIRIT, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Exiling Phoenix Down to pay for its ability is no sacrifice")
        .interaction(&[names::PIRATE_PEDDLERS])
        .battlefield(
            P0,
            &[
                names::PHOENIX_DOWN,
                names::PLAINS,
                names::PLAINS,
                names::PIRATE_PEDDLERS,
            ],
        )
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.activates(names::PHOENIX_DOWN, 0),
            Resolve,
            ME.controls(BEARS, 1),
            ME.counters(names::PIRATE_PEDDLERS, CounterKind::PlusOne, 0),
        ]),
];

/// Ether's mana ability exiles it for {U} and makes a delayed triggered ability ([CR 603.7a]):
/// "Delayed triggered abilities are created during the resolution of spells or abilities". The
/// spell its mana pays for is the next one cast.
///
/// [CR 603.7a]: https://yawgatog.com/resources/magic-rules/#R6037a
pub const EXILED_FOR_MANA: &[Scenario] =
    &[
        Scenario::new("Ether's mana pays for the spell that its delayed trigger copies")
            .interaction(&[names::UNSUMMON])
            .battlefield(P0, &[names::ETHER])
            .hand(P0, &[names::UNSUMMON])
            .battlefield(P1, &[BEARS, WOLF])
            .actions(&[
                ME.casts(names::UNSUMMON),
                ME.targets(BEARS),
                ME.has(Zone::Exile, names::ETHER, 1),
                stack(2),
                Resolve,
                ME.targets(WOLF),
                stack(2),
                Resolve,
                THEM.has(Zone::Hand, WOLF, 1),
                THEM.controls(BEARS, 1),
                Resolve,
                THEM.has(Zone::Hand, BEARS, 1),
            ]),
    ];

/// Player 1's removal spell aimed at Raubahn on their own turn.
const fn aimed_at_raubahn(name: &'static str) -> Scenario {
    Scenario::new(name)
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P1, &[REMOVAL])
}

const RAUBAHN: &str = names::RAUBAHN_BULL_OF_ALA_MHIGO;

/// "Ward—Pay life equal to Raubahn's power" reads the power as the ability resolves, or as it
/// last was ([CR 608.2h]): "the effect uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const LIFE_FOR: &[Scenario] = &[
    aimed_at_raubahn("Paying life equal to Raubahn's power lets the removal spell resolve")
        .battlefield(P0, &[RAUBAHN])
        .actions(&[
            THEM.casts(REMOVAL),
            stack(2),
            Resolve,
            THEM.yes(),
            THEM.life(18),
            Resolve,
            ME.has(Zone::Hand, RAUBAHN, 1),
        ]),
    aimed_at_raubahn("Declining to pay life counters the removal spell")
        .battlefield(P0, &[RAUBAHN])
        .actions(&[
            THEM.casts(REMOVAL),
            stack(2),
            Resolve,
            THEM.no(),
            THEM.life(20),
            stack(0),
            ME.controls(RAUBAHN, 1),
        ]),
    aimed_at_raubahn("Raubahn's power is read as the ward ability resolves")
        .interaction(&[names::GIANT_GROWTH])
        .battlefield(P0, &[RAUBAHN, names::FOREST])
        .hand(P0, &[names::GIANT_GROWTH])
        .actions(&[
            THEM.casts(REMOVAL),
            ME.casts(names::GIANT_GROWTH),
            Resolve,
            Resolve,
            THEM.yes(),
            THEM.life(15),
        ]),
    aimed_at_raubahn("Raubahn's last power is the ward cost once he has left")
        .interaction(&[names::VILLAGE_RITES])
        .battlefield(P0, &[RAUBAHN, names::SWAMP])
        .hand(P0, &[names::VILLAGE_RITES])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            THEM.casts(REMOVAL),
            ME.casts(names::VILLAGE_RITES),
            Resolve,
            Resolve,
            THEM.yes(),
            THEM.life(18),
        ]),
];

/// "Each player sacrifices half the non-God creatures they control of their choice, rounded
/// down": each counts their own, and all are sacrificed together ([CR 101.4]): "Then the actions
/// happen simultaneously."
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
pub const HALF_OF_THEIRS: &[Scenario] = &[
    Scenario::new("Each player sacrifices half of their own creatures")
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                BEARS,
                WOLF,
                THOPTER,
            ],
        )
        .battlefield(P1, &[BEARS, WOLF, THOPTER, ELK, SPIRIT])
        .hand(P0, &[names::ZODIARK_UMBRAL_GOD])
        .actions(&[
            ME.casts(names::ZODIARK_UMBRAL_GOD),
            Resolve,
            Resolve,
            ME.picks(THOPTER),
            THEM.picks(ELK),
            THEM.picks(THOPTER),
            ME.controls(BEARS, 1),
            ME.controls(WOLF, 1),
            ME.controls(THOPTER, 0),
            THEM.controls(THOPTER, 0),
            THEM.controls(ELK, 0),
            THEM.controls(SPIRIT, 1),
            // Zodiark triggers once for each of the three.
            ME.chooses(DecisionKind::TriggerOrder, names::ZODIARK_UMBRAL_GOD),
            ME.chooses(DecisionKind::TriggerOrder, names::ZODIARK_UMBRAL_GOD),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.pt(names::ZODIARK_UMBRAL_GOD, 8, 8),
        ]),
    Scenario::new("Half of one creature is none")
        .battlefield(P0, &[names::SWAMP; 5])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[names::ZODIARK_UMBRAL_GOD])
        .actions(&[
            ME.casts(names::ZODIARK_UMBRAL_GOD),
            Resolve,
            Resolve,
            stack(0),
            THEM.controls(BEARS, 1),
        ]),
];

const CHOCO: &str = names::CHOCO_SEEKER_OF_PARADISE;
const BIRD: &str = names::STORM_CROW;

/// Choco and two other Birds attack with these cards on top of the library.
const fn chocobos(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[BIRD])
        .battlefield(P0, &[CHOCO, BIRD, BIRD])
        .library(P0, &[BEARS, names::FOREST, names::PLAINS, names::ISLAND])
        .library(P1, &[names::ISLAND; 3])
}

/// "You may put one of them into your hand. Then put any number of land cards from among them
/// onto the battlefield tapped and the rest into your graveyard." The second pick is among what
/// the first left.
pub const TWO_PICKS: &[Scenario] = &[
    chocobos("One card goes to the hand and then the lands onto the battlefield").actions(&[
        ME.attacks_with(CHOCO),
        ME.attacks_with(BIRD),
        ME.attacks_with(BIRD),
        Resolve,
        ME.yes(),
        ME.picks(BEARS),
        ME.picks_up_to(names::FOREST),
        ME.picks_up_to(names::PLAINS),
        ME.has(Zone::Hand, BEARS, 1),
        ME.tapped(names::FOREST, 1),
        ME.tapped(names::PLAINS, 1),
        ME.has_cards(Zone::Graveyard, 0),
        ME.library_top(&[names::ISLAND]),
        // The landfall ability triggers for each land.
        ME.chooses(DecisionKind::TriggerOrder, CHOCO),
        stack(2),
        Resolve,
        Resolve,
        ME.pt(CHOCO, 5, 5),
    ]),
    chocobos("Declining the hand and one land leaves the rest for the graveyard").actions(&[
        ME.attacks_with(CHOCO),
        ME.attacks_with(BIRD),
        ME.attacks_with(BIRD),
        Resolve,
        ME.no(),
        ME.picks_up_to(names::PLAINS),
        ME.done_picking(),
        ME.has_cards(Zone::Hand, 0),
        ME.tapped(names::PLAINS, 1),
        ME.has(Zone::Graveyard, BEARS, 1),
        ME.has(Zone::Graveyard, names::FOREST, 1),
        Resolve,
        ME.pt(CHOCO, 4, 5),
    ]),
    Scenario::new("With no land left the second pick isn't asked")
        .battlefield(P0, &[CHOCO])
        .library(P0, &[names::FOREST, names::ISLAND])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.attacks_with(CHOCO),
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.has_cards(Zone::Graveyard, 0),
            stack(0),
        ]),
];

const VIVI: &str = names::VIVI_ORNITIER;
const VIVI_3: &[Permanent] = &[Permanent::new(VIVI).counters(CounterKind::PlusOne, 3)];

/// "{0}: Add X mana in any combination of {U} and/or {R}, where X is Vivi Ornitier's power.
/// Activate only during your turn and only once each turn." It costs no tap, so a payment uses it
/// as any mana source, once.
pub const ANY_COMBINATION: &[Scenario] = &[
    Scenario::new("Vivi's power is so much mana of either color, once each turn")
        .permanents(P0, VIVI_3)
        .hand(P0, &[REMOVAL])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(VIVI, 0),
            ME.chooses_color(Colors::BLUE),
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::BLUE),
            ME.mana(ManaColor::Blue, 2),
            ME.mana(ManaColor::Red, 1),
            ME.tapped(VIVI, 0),
            ME.can_activate(VIVI, false),
            ME.casts(REMOVAL),
            Resolve,
            THEM.life(19),
            ME.pt(VIVI, 4, 7),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("Vivi makes no mana during another player's turn")
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, VIVI_3)
        .battlefield(P0, &[names::ISLAND])
        .actions(&[ME.can_activate(VIVI, false)]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (LEVIATHAN, GENERIC_FOR),
    (names::SYNCOPATE, UNLESS_X),
    (names::PHOENIX_DOWN, EXILE_THIS),
    (names::ETHER, EXILED_FOR_MANA),
    (RAUBAHN, LIFE_FOR),
    (names::ZODIARK_UMBRAL_GOD, HALF_OF_THEIRS),
    (CHOCO, TWO_PICKS),
    (VIVI, ANY_COMBINATION),
];
