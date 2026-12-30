//! Something done for each vote with its voter named ([`vellum_card::ChoiceEffect::ForEachVote`]),
//! escape for a mana cost of its own ([`vellum_card::Modification::GrantEscapeAt`]), a card played
//! on any turn with enough attackers, and parley's reward for each nonland card revealed
//! ([`vellum_card::phrases::NONLAND_REVEALED_COUNT`]).

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::tokens::{CLUE_TOKEN, MAP_TOKEN};
use crate::{names, props};

const EXPROPRIATE: &str = names::EXPROPRIATE;
const LOCKER: &str = names::THE_GRIM_CAPTAINS_LOCKER;
const CAPTAIN: &str = names::BOROS_STRIKE_CAPTAIN;
const RESEARCHER: &str = names::INNOCUOUS_RESEARCHER;
const NEGOTIATOR: &str = names::STORM_FLEET_NEGOTIATOR;

const VALEYARD: &str = names::THE_VALEYARD;
const DESDEMONA: &str = names::DESDEMONA_FREEDOMS_EDGE;
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const THREATEN: &str = names::THREATEN;
const MURDER: &str = names::MURDER;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
/// A creature that costs {0}.
const THOPTER: &str = props::COLORLESS_CREATURE.card;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const TIME: u8 = 0;
const MONEY: u8 = 1;

/// Whether player 0 can begin to cast `card` from `zone` now.
const fn castable(zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card,
        available,
    })
}

/// Player 0 casts `card` from their graveyard for the granted cost with this number.
const fn escapes_for(card: &'static str, number: u8) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_keyed(number),
    }
}

/// "For each time vote, take an extra turn after this one. For each money vote, choose a permanent
/// owned by the voter and gain control of it. Exile Expropriate."
const TIME_OR_MONEY: &[Scenario] = &[
    Scenario::new("one time vote and one money vote give a turn and a permanent")
        .battlefield(P0, &[ISLAND; 9])
        .hand(P0, &[EXPROPRIATE, FOREST])
        .library(P0, &[PLAINS; 3])
        .battlefield(P1, &[BEARS, ELK])
        .actions(&[
            ME.casts(EXPROPRIATE),
            Resolve,
            ME.chooses_number(TIME),
            THEM.chooses_number(MONEY),
            ME.picks(BEARS),
            ME.controls(BEARS, 1),
            THEM.controls(ELK, 1),
            ME.has(Zone::Exile, EXPROPRIATE, 1),
            advance_to(2, TurnStep::PrecombatMain),
            ME.plays(FOREST),
        ]),
    Scenario::new("two time votes of three are two extra turns, and money names its own voter")
        .seats(3)
        .battlefield(P0, &[ISLAND; 9])
        .hand(P0, &[EXPROPRIATE, FOREST])
        .library(P0, &[PLAINS; 4])
        .battlefield(P1, &[THOPTER])
        .battlefield(P2, &[BEARS, ELK])
        .actions(&[
            Player(P0).casts(EXPROPRIATE),
            Resolve,
            Player(P0).chooses_number(TIME),
            Player(P1).chooses_number(TIME),
            Player(P2).chooses_number(MONEY),
            Player(P0).picks(ELK),
            Player(P0).controls(ELK, 1),
            Player(P1).controls(THOPTER, 1),
            Player(P2).controls(BEARS, 1),
            advance_to(2, TurnStep::PrecombatMain),
            Player(P0).plays(FOREST),
            Player(P0).done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            Player(P0).plays(PLAINS),
        ]),
    Scenario::new("a money vote may take a permanent of the voter that its chooser had borrowed")
        .interaction(&[THREATEN])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN,
                MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[THREATEN, EXPROPRIATE])
        .library(P0, &[PLAINS; 3])
        .battlefield(P1, &[BEARS, ELK])
        .actions(&[
            ME.casts(THREATEN),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.casts(EXPROPRIATE),
            Resolve,
            ME.chooses_number(TIME),
            THEM.chooses_number(MONEY),
            ME.picks(BEARS),
            THEM.controls(ELK, 1),
            ME.done_attacking(),
            // What Threaten did has ended.
            advance_to(2, TurnStep::PrecombatMain),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("a player who votes for money twice gives up two permanents")
        .interaction(&[VALEYARD])
        .battlefield(P0, &[ISLAND; 9])
        .hand(P0, &[EXPROPRIATE])
        .battlefield(P1, &[VALEYARD, BEARS, ELK])
        .actions(&[
            ME.casts(EXPROPRIATE),
            Resolve,
            ME.chooses_number(TIME),
            THEM.chooses_number(MONEY),
            THEM.chooses_number(MONEY),
            ME.picks(BEARS),
            ME.picks(ELK),
            ME.controls(BEARS, 1),
            ME.controls(ELK, 1),
            THEM.controls(VALEYARD, 1),
        ]),
    Scenario::new("a money vote of a player who owns no permanent takes nothing")
        .battlefield(P0, &[ISLAND; 9])
        .hand(P0, &[EXPROPRIATE, FOREST])
        .library(P0, &[PLAINS; 3])
        .actions(&[
            ME.casts(EXPROPRIATE),
            Resolve,
            ME.chooses_number(TIME),
            THEM.chooses_number(MONEY),
            ME.has(Zone::Exile, EXPROPRIATE, 1),
            advance_to(2, TurnStep::PrecombatMain),
            ME.plays(FOREST),
        ]),
];

/// "Until end of turn, each creature card in your graveyard gains "Escape—{3}{B}, Exile four other
/// cards from your graveyard.""
const ESCAPES: &[Scenario] = &[
    Scenario::new("a creature card escapes for the Locker's own cost and four other cards")
        .battlefield(P0, &[LOCKER, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS, ISLAND, MOUNTAIN, FOREST, PLAINS])
        .actions(&[
            ME.activates(LOCKER, 1),
            Resolve,
            escapes_for(BEARS, 3),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(SWAMP, 4),
            ME.has_cards(Zone::Graveyard, 0),
            ME.has_cards(Zone::Exile, 4),
        ]),
    Scenario::new(
        "a creature card has escape only from the Locker's ability to the end of the turn",
    )
    .interaction(&[MURDER])
    .battlefield(
        P0,
        &[LOCKER, ELK, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
    )
    .hand(P0, &[MURDER])
    .graveyard(P0, &[BEARS, ISLAND, MOUNTAIN, FOREST, PLAINS])
    .library(P0, &[PLAINS; 3])
    .library(P1, &[PLAINS; 3])
    .actions(&[
        castable(Zone::Graveyard, BEARS, false),
        ME.activates(LOCKER, 1),
        Resolve,
        ME.casts(MURDER),
        Resolve,
        ME.has(Zone::Graveyard, ELK, 1),
        castable(Zone::Graveyard, BEARS, true),
        castable(Zone::Graveyard, ELK, false),
        advance_to(3, TurnStep::PrecombatMain),
        castable(Zone::Graveyard, BEARS, false),
    ]),
    Scenario::new("three other cards are too few for the Locker's escape")
        .battlefield(P0, &[LOCKER, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS, ISLAND, MOUNTAIN, FOREST])
        .actions(&[
            ME.activates(LOCKER, 1),
            Resolve,
            castable(Zone::Graveyard, BEARS, false),
        ]),
    Scenario::new("a card with two granted escapes is cast for the one its player chooses")
        .interaction(&[DESDEMONA])
        .battlefield(P0, &[LOCKER, DESDEMONA, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS, ISLAND, MOUNTAIN, FOREST, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(DESDEMONA),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            // No green mana, so Desdemona's escape can't be paid.
            castable(Zone::Graveyard, BEARS, false),
            ME.activates(LOCKER, 1),
            Resolve,
            castable(Zone::Graveyard, BEARS, true),
            escapes_for(BEARS, 3),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has_cards(Zone::Exile, 4),
        ]),
];

/// "Exile the top card of your library. During any turn you attacked with three or more creatures,
/// you may play that card."
const WITH_THREE_ATTACKERS: &[Scenario] = &[
    Scenario::new("the exiled card is played on each turn with three attackers and no other")
        .battlefield(P0, &[CAPTAIN, BEARS, ELK])
        .library(P0, &[THOPTER, FOREST, FOREST, FOREST, FOREST])
        .library(P1, &[FOREST; 4])
        .actions(&[
            ME.attacks_with(CAPTAIN),
            ME.attacks_with(BEARS),
            ME.attacks_with(ELK),
            Resolve,
            ME.has(Zone::Exile, THOPTER, 1),
            advance_to(1, TurnStep::PostcombatMain),
            castable(Zone::Exile, THOPTER, true),
            advance_to(3, TurnStep::PrecombatMain),
            castable(Zone::Exile, THOPTER, false),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(ELK),
            ME.done_attacking(),
            advance_to(3, TurnStep::PostcombatMain),
            castable(Zone::Exile, THOPTER, false),
            advance_to(5, TurnStep::PrecombatMain),
            ME.passes(),
            ME.attacks_with(CAPTAIN),
            ME.attacks_with(BEARS),
            ME.attacks_with(ELK),
            Resolve,
            advance_to(5, TurnStep::PostcombatMain),
            ME.casts(THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
        ]),
    Scenario::new("two creatures that attack twice in a turn are not three attackers")
        .interaction(&[ASSAULT])
        .battlefield(
            P0,
            &[CAPTAIN, BEARS, ELK, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[ASSAULT])
        .library(P0, &[THOPTER, FOREST, FOREST])
        .library(P1, &[FOREST; 3])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CAPTAIN),
            ME.attacks_with(BEARS),
            ME.attacks_with(ELK),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(ELK),
            ME.done_attacking(),
            advance_to(3, TurnStep::PostcombatMain),
            ME.casts(ASSAULT),
            Resolve,
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(ELK),
            ME.done_attacking(),
            advance_to(3, TurnStep::PostcombatMain),
            castable(Zone::Exile, THOPTER, false),
        ]),
    Scenario::new("the exiled land is played after the Captain has left the battlefield")
        .interaction(&[MURDER])
        .battlefield(P0, &[CAPTAIN, BEARS, ELK, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .library(P0, &[PLAINS, FOREST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CAPTAIN),
            ME.attacks_with(BEARS),
            ME.attacks_with(ELK),
            Resolve,
            ME.casts(MURDER),
            ME.targets(CAPTAIN),
            Resolve,
            ME.controls(CAPTAIN, 0),
            advance_to(1, TurnStep::PostcombatMain),
            ME.plays(PLAINS),
            ME.controls(PLAINS, 1),
        ]),
];

/// "Each player reveals the top card of their library. For each nonland card revealed this way, you
/// investigate. Then each player draws a card." And "you may untap all lands you control. If you do,
/// you can't cast spells until your next turn."
const INVESTIGATES: &[Scenario] = &[
    Scenario::new("the Researcher investigates for each nonland card, and each player draws")
        .battlefield(P0, &[RESEARCHER])
        .library(P0, &[BEARS, FOREST])
        .library(P1, &[ELK, FOREST])
        .actions(&[
            ME.attacks_with(RESEARCHER),
            Resolve,
            ME.controls(CLUE_TOKEN, 2),
            ME.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Hand, ELK, 1),
        ]),
    Scenario::new(
        "untapping the lands stops the Researcher's player from casting until their turn",
    )
    // The Locker gives its player something to do, so that they are asked again.
    .interaction(&[BOLT, LOCKER])
    .battlefield(P0, &[RESEARCHER, MOUNTAIN, LOCKER])
    .permanents(P0, &[Permanent::new(FOREST).tapped()])
    .hand(P0, &[BOLT])
    .library(P0, &[PLAINS; 3])
    .library(P1, &[PLAINS; 3])
    .at(1, P0, TurnStep::PostcombatMain)
    .actions(&[
        castable(Zone::Hand, BOLT, true),
        advance_to(1, TurnStep::End),
        castable(Zone::Hand, BOLT, true),
        Resolve,
        ME.yes(),
        ME.tapped(FOREST, 0),
        castable(Zone::Hand, BOLT, false),
        advance_to(3, TurnStep::PrecombatMain),
        castable(Zone::Hand, BOLT, true),
    ]),
    Scenario::new("leaving the lands tapped lets the Researcher's player go on casting")
        .interaction(&[BOLT])
        .battlefield(P0, &[RESEARCHER, MOUNTAIN])
        .permanents(P0, &[Permanent::new(FOREST).tapped()])
        .hand(P0, &[BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.no(),
            ME.tapped(FOREST, 1),
            castable(Zone::Hand, BOLT, true),
        ]),
];

/// "For each nonland card revealed this way, you create a Map token."
const MAPS: &[Scenario] = &[
    Scenario::new("the Negotiator makes a Map only for the nonland card revealed")
        .battlefield(P0, &[NEGOTIATOR])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[ELK, FOREST])
        .actions(&[
            ME.attacks_with(NEGOTIATOR),
            Resolve,
            ME.controls(MAP_TOKEN, 1),
            ME.has(Zone::Hand, FOREST, 1),
            THEM.has(Zone::Hand, ELK, 1),
        ]),
    Scenario::new("a player with no library reveals nothing for the Negotiator")
        .seats(3)
        .battlefield(P0, &[NEGOTIATOR])
        .library(P0, &[BEARS, FOREST])
        .library(P1, &[])
        .library(P2, &[ELK, FOREST])
        .actions(&[
            Player(P0).attacks_with(NEGOTIATOR),
            Player(P0).answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            Resolve,
            Player(P0).controls(MAP_TOKEN, 2),
            Player(P2).has(Zone::Hand, ELK, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EXPROPRIATE, TIME_OR_MONEY),
    (LOCKER, ESCAPES),
    (CAPTAIN, WITH_THREE_ATTACKERS),
    (RESEARCHER, INVESTIGATES),
    (NEGOTIATOR, MAPS),
];
