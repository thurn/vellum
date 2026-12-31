//! Attraction decks (see CR 718): opening Attractions in the deck's order, the junkyard that takes one
//! instead of a graveyard or a hand, and the visit of each with the rolled number lit up.

use vellum_card::{AttractionPrint, Castings, CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{Action, Permanent, Player, Resolve, advance_to, stack};

use crate::names;

const ATTENDANT: &str = names::DEADBEAT_ATTENDANT;
const STEP: &str = names::STEP_RIGHT_UP;
const BOOTH: &str = names::INFORMATION_BOOTH;
const SHATTER: &str = names::SHATTER;
const BOOMERANG: &str = names::BOOMERANG;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const ENSOUL: &str = names::ENSOUL_ARTIFACT;
const OCTOPUS: &str = names::SEA_DASHER_OCTOPUS;
const MURDER: &str = names::MURDER;
const CUTTER: &str = names::LINE_CUTTER;
const GAMER: &str = names::THE_MOST_DANGEROUS_GAMER;
const BEEBLE: &str = names::PICK_A_BEEBLE;
const BAMBOOZLING: &str = names::BAMBOOZLING_BEEBLE;
const TREASURE: &str = "Treasure Token";

/// Two printings of Information Booth in `data/supplements.json`, 218a and 218b, by the number lit up
/// beside 6.
const BOOTH_TWO: AttractionPrint = AttractionPrint(49);
const BOOTH_THREE: AttractionPrint = AttractionPrint(50);

const SWAMPS: &[&str] = &[names::SWAMP, names::SWAMP, names::SWAMP, names::SWAMP];
const LANDS: &[&str] = &[names::FOREST, names::PLAINS];

const OPENS: &[Scenario] = &[
    Scenario::new("Deadbeat Attendant opens the top card of the Attraction deck")
        .interaction(&[BOOTH])
        .attractions(P0, &[BOOTH_TWO, BOOTH_THREE])
        .attractions(P1, &[BOOTH_THREE])
        .battlefield(P0, SWAMPS)
        .hand(P0, &[ATTENDANT])
        .actions(&[
            Player(P0).casts(ATTENDANT),
            Resolve,
            Resolve,
            Player(P0).controls(BOOTH, 1),
            Player(P1).controls(BOOTH, 0),
            Player(P0).has(Zone::Command, BOOTH, 0),
        ]),
    Scenario::new("Deadbeat Attendant opens the printing lit 3 and 6 when it is on top")
        .interaction(&[BOOTH])
        .attractions(P0, &[BOOTH_THREE, BOOTH_TWO])
        .battlefield(P0, SWAMPS)
        .hand(P0, &[ATTENDANT])
        .actions(&[
            Player(P0).casts(ATTENDANT),
            Resolve,
            Resolve,
            Player(P0).controls(BOOTH, 1),
        ]),
    Scenario::new("Deadbeat Attendant opens nothing for a player with no Attraction deck")
        .battlefield(P0, SWAMPS)
        .hand(P0, &[ATTENDANT])
        .actions(&[
            Player(P0).casts(ATTENDANT),
            Resolve,
            Resolve,
            Player(P0).controls(ATTENDANT, 1),
        ]),
];

const OPENS_TWO: &[Scenario] = &[
    Scenario::new("Step Right Up opens two of three Attractions")
        .interaction(&[BOOTH])
        .attractions(P0, &[BOOTH_TWO, BOOTH_THREE, BOOTH_TWO])
        .attractions(P1, &[BOOTH_TWO])
        .battlefield(P0, SWAMPS)
        .hand(P0, &[STEP])
        .actions(&[
            Player(P0).casts(STEP),
            Resolve,
            Player(P0).controls(BOOTH, 2),
            Player(P1).controls(BOOTH, 0),
            Player(P0).has(Zone::Graveyard, STEP, 1),
        ]),
    Scenario::new("Step Right Up opens the last Attraction of a deck of one")
        .interaction(&[BOOTH])
        .attractions(P0, &[BOOTH_THREE])
        .battlefield(P0, SWAMPS)
        .hand(P0, &[STEP])
        .actions(&[
            Player(P0).casts(STEP),
            Resolve,
            Player(P0).controls(BOOTH, 1),
        ]),
];

const VISITS: &[Scenario] = &[
    Scenario::new("a roll of 6 visits Information Booth, which every printing lights")
        .battlefield(P0, &[BOOTH])
        .library(P0, LANDS)
        .visits(P0, 6)
        .actions(&[Resolve, Player(P0).has(Zone::Hand, names::FOREST, 1)]),
    Scenario::new("a roll of 1 visits no Information Booth")
        .battlefield(P0, &[BOOTH])
        .library(P0, LANDS)
        .visits(P0, 1)
        .actions(&[Player(P0).has_cards(Zone::Hand, 0)]),
    Scenario::new("a roll visits only its own player's Information Booth")
        .battlefield(P0, &[BOOTH])
        .battlefield(P1, &[BOOTH])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .visits(P0, 6)
        .actions(&[
            Resolve,
            Player(P0).has_cards(Zone::Hand, 1),
            Player(P1).has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("a destroyed Information Booth goes to its owner's junkyard")
        .interaction(&[SHATTER])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .battlefield(P1, &[BOOTH])
        .hand(P0, &[SHATTER])
        .actions(&[
            Player(P0).casts(SHATTER),
            Resolve,
            Player(P1).has(Zone::Command, BOOTH, 1),
            Player(P1).has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("Boomerang puts Information Booth into the junkyard, not a hand")
        .interaction(&[BOOMERANG])
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[BOOTH])
        .hand(P0, &[BOOMERANG])
        .actions(&[
            Player(P0).casts(BOOMERANG),
            Player(P0).targets(BOOTH),
            Resolve,
            Player(P1).has(Zone::Command, BOOTH, 1),
            Player(P1).has_cards(Zone::Hand, 0),
        ]),
];

/// What an Attraction's card back does beside the rest of the rules.
const BACKS: &[Scenario] = &[Scenario::new(
    "a creature merged with Information Booth is put aside with it and does not die",
)
.interaction(&[ENSOUL, OCTOPUS, MURDER])
.battlefield(
    P0,
    &[
        ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP, BOOTH,
    ],
)
.hand(P0, &[ENSOUL, OCTOPUS, MURDER])
.actions(&[
    Player(P0).casts(ENSOUL),
    Resolve,
    // For its mutate cost, over the Attraction.
    Action::Cast {
        player: P0,
        card: OCTOPUS,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    },
    Resolve,
    Player(P0).yes(),
    Player(P0).controls(OCTOPUS, 1),
    Player(P0).casts(MURDER),
    Resolve,
    // CR 731.3d: a replacement effect applies to every card of the permanent.
    Player(P0).has(Zone::Graveyard, OCTOPUS, 0),
    Player(P0).has(Zone::Command, OCTOPUS, 1),
    Player(P0).has(Zone::Command, BOOTH, 1),
])];

/// Two printings of Information Booth, lit on 2 and 6 and on 3 and 6, of which one roll visits those
/// with its number.
const TWO_BOOTHS: Scenario = Scenario::setup()
    .interaction(&[STEP, BOOTH])
    .attractions(P0, &[BOOTH_TWO, BOOTH_THREE])
    .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
    .battlefield(P0, &[SWAMP; 8])
    .hand(P0, &[STEP, CUTTER]);

const CUTS: &[Scenario] = &[
    TWO_BOOTHS
        .titled("Line Cutter's roll of 2 visits only the printing of Information Booth lit on 2")
        .rolls(&[2])
        .actions(&[
            Player(P0).casts(STEP),
            Resolve,
            Player(P0).controls(BOOTH, 2),
            Player(P0).casts(CUTTER),
            Resolve,
            Resolve,
            stack(1),
            Resolve,
            Player(P0).has_cards(Zone::Hand, 1),
        ]),
    TWO_BOOTHS
        .titled("Line Cutter's roll of 6 visits both printings of Information Booth")
        .rolls(&[6])
        .actions(&[
            Player(P0).casts(STEP),
            Resolve,
            Player(P0).casts(CUTTER),
            Resolve,
            Resolve,
            Player(P0).chooses(DecisionKind::TriggerOrder, BOOTH),
            stack(2),
            Resolve,
            Resolve,
            Player(P0).has_cards(Zone::Hand, 2),
        ]),
    TWO_BOOTHS
        .titled("Line Cutter's roll of 1 visits neither printing of Information Booth")
        .rolls(&[1])
        .actions(&[
            Player(P0).casts(STEP),
            Resolve,
            Player(P0).casts(CUTTER),
            Resolve,
            Resolve,
            stack(0),
            Player(P0).controls(BOOTH, 2),
            Player(P0).has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Line Cutter rolls for a player with no Attraction and visits nothing")
        .rolls(&[6])
        .battlefield(P0, SWAMPS)
        .hand(P0, &[CUTTER])
        .actions(&[
            Player(P0).casts(CUTTER),
            Resolve,
            Resolve,
            stack(0),
            Player(P0).controls(CUTTER, 1),
        ]),
];

/// An opponent has Bamboozling Beeble make the player with Line Cutter roll one die more, and picks
/// the roll that never happened (see CR 706.6).
const IGNORED: &[Scenario] = &[TWO_BOOTHS
    .titled("the roll of 6 that Bamboozling Beeble ignores visits nothing, and the kept 3 does")
    .interaction(&[STEP, BOOTH, CUTTER])
    .battlefield(P1, &[BAMBOOZLING, ISLAND])
    .rolls(&[6, 3])
    .actions(&[
        Player(P0).casts(STEP),
        Resolve,
        Player(P0).controls(BOOTH, 2),
        Player(P0).casts(CUTTER),
        Player(P0).passes(),
        Player(P1).activates(BAMBOOZLING, 1),
        Player(P1).targets_player(Player(P0)),
        Resolve,
        Resolve,
        Resolve,
        Player(P1).deciding(DecisionKind::Mode, 2),
        Player(P1).answers(DecisionKind::Mode, Pick::Number { n: 6 }),
        stack(1),
        Resolve,
        Player(P0).has_cards(Zone::Hand, 1),
    ])];

/// The roll that the rules make in each precombat main phase (see CR 703.4g).
const MAIN_PHASE: &[Scenario] = &[Scenario::new(
    "the next precombat main phase of the player with Information Booth rolls once",
)
.battlefield(P0, &[BOOTH])
.library(P0, &[ISLAND, ISLAND, ISLAND])
.rolls(&[6])
.actions(&[
    advance_to(3, TurnStep::PrecombatMain),
    stack(1),
    Resolve,
    // One for the draw step and one for the visit.
    Player(P0).has_cards(Zone::Hand, 2),
    advance_to(3, TurnStep::PostcombatMain),
    stack(0),
])];

/// Pick-a-Beeble with no luck counters, with five and with six.
const UNLUCKY: &[Permanent] = &[Permanent::new(BEEBLE)];
const LUCKY_5: &[Permanent] = &[Permanent::new(BEEBLE).counters(CounterKind::Luck, 5)];
const LUCKY_6: &[Permanent] = &[Permanent::new(BEEBLE).counters(CounterKind::Luck, 6)];

const PRIZES: &[Scenario] = &[
    Scenario::new("five luck counters claim no prize of Pick-a-Beeble")
        .interaction(&[BOOTH])
        .permanents(P0, UNLUCKY)
        .attractions(P0, &[BOOTH_TWO])
        .visits(P0, 6)
        .rolls(&[5])
        .actions(&[
            Resolve,
            Player(P0).counters(BEEBLE, CounterKind::Luck, 5),
            Player(P0).controls(TREASURE, 1),
            Player(P0).controls(BOOTH, 0),
        ]),
    Scenario::new("a sixth luck counter claims the prize of Pick-a-Beeble")
        .interaction(&[BOOTH])
        .permanents(P0, LUCKY_5)
        .attractions(P0, &[BOOTH_TWO])
        .visits(P0, 6)
        .rolls(&[1])
        .actions(&[
            Resolve,
            Player(P0).controls(TREASURE, 3),
            Player(P0).controls(BEEBLE, 0),
            Player(P0).has(Zone::Command, BEEBLE, 1),
            Player(P0).controls(BOOTH, 1),
        ]),
];

const GAMES: &[Scenario] = &[
    Scenario::new("The Most Dangerous Gamer opens an Attraction as it enters and grows")
        .interaction(&[BOOTH])
        .attractions(P0, &[BOOTH_TWO])
        .battlefield(P0, &[SWAMP, SWAMP, names::FOREST, names::FOREST])
        .hand(P0, &[GAMER])
        .actions(&[
            Player(P0).casts(GAMER),
            Resolve,
            Resolve,
            Player(P0).controls(BOOTH, 1),
            Resolve,
            Player(P0).pt(GAMER, 3, 3),
        ]),
    Scenario::new("The Most Dangerous Gamer opens an Attraction as it attacks")
        .interaction(&[BOOTH])
        .attractions(P0, &[BOOTH_TWO])
        .battlefield(P0, &[GAMER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(GAMER),
            Resolve,
            Player(P0).controls(BOOTH, 1),
            Resolve,
            Player(P0).pt(GAMER, 3, 3),
        ]),
    Scenario::new("The Most Dangerous Gamer destroys one permanent for a prize claimed")
        .interaction(&[BOOTH, BEEBLE])
        .battlefield(P0, &[GAMER])
        .battlefield(P1, &[ISLAND])
        .permanents(P0, LUCKY_5)
        .attractions(P0, &[BOOTH_TWO])
        .visits(P0, 6)
        .rolls(&[1])
        .actions(&[
            Resolve,
            Player(P0).controls(BOOTH, 1),
            Player(P0).chooses(DecisionKind::TriggerOrder, GAMER),
            Player(P0).targets(ISLAND),
            stack(2),
            Resolve,
            Resolve,
            Player(P1).controls(ISLAND, 0),
            Player(P0).pt(GAMER, 3, 3),
        ]),
    Scenario::new("a prize is claimed once though Pick-a-Beeble was destroyed in response")
        .interaction(&[BOOTH, BEEBLE, SHATTER])
        .battlefield(P0, &[GAMER, names::MOUNTAIN, names::MOUNTAIN])
        .battlefield(P1, &[ISLAND])
        .permanents(P0, LUCKY_6)
        .attractions(P0, &[BOOTH_TWO])
        .hand(P0, &[SHATTER])
        .visits(P0, 6)
        .rolls(&[1])
        .actions(&[
            Player(P0).casts(SHATTER),
            Resolve,
            Player(P0).has(Zone::Command, BEEBLE, 1),
            Resolve,
            Player(P0).controls(TREASURE, 3),
            Player(P0).controls(BOOTH, 1),
            Player(P0).chooses(DecisionKind::TriggerOrder, GAMER),
            Player(P0).targets(ISLAND),
            Player(P1).controls(ISLAND, 0),
            Player(P0).pt(GAMER, 3, 3),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ATTENDANT, OPENS),
    (STEP, OPENS_TWO),
    (BOOTH, VISITS),
    (BOOTH, BACKS),
    (BOOTH, MAIN_PHASE),
    (CUTTER, CUTS),
    (BAMBOOZLING, IGNORED),
    (GAMER, GAMES),
    (BEEBLE, PRIZES),
];
