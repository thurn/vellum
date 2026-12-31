//! Attraction decks (see CR 718): opening Attractions in the deck's order, the junkyard that takes one
//! instead of a graveyard or a hand, and the visit of each with the rolled number lit up.

use vellum_card::{AttractionPrint, Castings, FaceIx};
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, Assertion, Player, Resolve};

use crate::names;

const ATTENDANT: &str = names::DEADBEAT_ATTENDANT;
const STEP: &str = names::STEP_RIGHT_UP;
const BOOTH: &str = names::INFORMATION_BOOTH;
const SHATTER: &str = names::SHATTER;
const BOOMERANG: &str = names::BOOMERANG;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const RELEASE: &str = names::RELEASE_TO_THE_WIND;
const ENSOUL: &str = names::ENSOUL_ARTIFACT;
const OCTOPUS: &str = names::SEA_DASHER_OCTOPUS;
const MURDER: &str = names::MURDER;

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
const BACKS: &[Scenario] = &[
    Scenario::new("an exiled Information Booth can't be cast, even without paying")
        .interaction(&[RELEASE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BOOTH])
        .hand(P0, &[RELEASE])
        .actions(&[
            Player(P0).casts(RELEASE),
            Resolve,
            Player(P0).has(Zone::Exile, BOOTH, 1),
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: BOOTH,
                available: false,
            }),
        ]),
    Scenario::new("a creature merged with Information Booth is put aside with it and does not die")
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
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ATTENDANT, OPENS),
    (STEP, OPENS_TWO),
    (BOOTH, VISITS),
    (BOOTH, BACKS),
];
