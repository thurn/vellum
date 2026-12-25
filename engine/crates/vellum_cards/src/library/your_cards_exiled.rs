//! "Whenever one or more cards are put into exile from your library and/or your graveyard": once
//! for all the cards one event exiles ([CR 603.2c]), whoever exiles them, for a cost or by an
//! effect. "Your" library and graveyard are those of the ability's controller.
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const LAELIA: &str = names::LAELIA_THE_BLADE_REFORGED;
const GLIMPSE: &str = names::GLIMPSE_THE_IMPOSSIBLE;
const CRUISE: &str = names::TREASURE_CRUISE;
const CRYPT: &str = names::TORMODS_CRYPT;
const ELF: &str = names::BLOODBRAID_ELF;
const EXTRACTION: &str = names::SURGICAL_EXTRACTION;
const ROBBERY: &str = names::OUTRAGEOUS_ROBBERY;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const BEARS: &str = props::GREEN_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
/// The third player.
const OTHER: Player = Player(P2);

const EXILED: &[Scenario] = &[
    Scenario::new("The card Laelia exiles as it attacks gives it a counter and may be played")
        .battlefield(P0, &[LAELIA])
        .library(P0, &[MOUNTAIN, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LAELIA),
            stack(1),
            Resolve,
            ME.has(Zone::Exile, MOUNTAIN, 1),
            stack(1),
            Resolve,
            ME.counters(LAELIA, CounterKind::PlusOne, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.plays(MOUNTAIN),
            ME.controls(MOUNTAIN, 1),
        ]),
    Scenario::new("Three cards exiled together from a library give Laelia one counter")
        .interaction(&[GLIMPSE])
        .battlefield(P0, &[LAELIA, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[GLIMPSE])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(GLIMPSE),
            Resolve,
            ME.has_cards(Zone::Exile, 3),
            stack(1),
            Resolve,
            ME.pt(LAELIA, 3, 3),
        ]),
    Scenario::new("The cards exiled to delve give Laelia one counter before the spell resolves")
        .interaction(&[CRUISE])
        .battlefield(P0, &[LAELIA, ISLAND])
        .hand(P0, &[CRUISE])
        .graveyard(P0, &[BEARS; 7])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.casts(CRUISE),
            ME.has(Zone::Exile, BEARS, 7),
            stack(2),
            Resolve,
            ME.pt(LAELIA, 3, 3),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("Cascade exiles its cards one at a time and gives Laelia a counter for each")
        .interaction(&[ELF])
        .battlefield(P0, &[LAELIA, MOUNTAIN, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[ELF])
        .library(P0, &[ISLAND, MOUNTAIN, BEARS, ISLAND])
        .actions(&[
            ME.casts(ELF),
            stack(2),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.chooses(DecisionKind::TriggerOrder, LAELIA),
            ME.chooses(DecisionKind::TriggerOrder, LAELIA),
            stack(4),
            Resolve,
            Resolve,
            Resolve,
            ME.pt(LAELIA, 5, 5),
        ]),
    Scenario::new("Cards exiled together from a library and a graveyard are one event")
        .interaction(&[EXTRACTION])
        .battlefield(P0, &[LAELIA, SWAMP])
        .hand(P0, &[EXTRACTION])
        .graveyard(P0, &[BEARS])
        .library(P0, &[BEARS, ISLAND])
        .actions(&[
            ME.casts(EXTRACTION),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(BEARS),
            ME.has(Zone::Exile, BEARS, 2),
            stack(1),
            Resolve,
            ME.pt(LAELIA, 3, 3),
        ]),
    Scenario::new("An opponent who exiles your graveyard gives your Laelia a counter")
        .interaction(&[CRYPT])
        .battlefield(P0, &[LAELIA])
        .graveyard(P0, &[ISLAND, BEARS])
        .battlefield(P1, &[CRYPT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.activates(CRYPT, 0),
            THEM.targets_player(ME),
            Resolve,
            ME.has_cards(Zone::Exile, 2),
            ME.pt(LAELIA, 3, 3),
        ]),
    Scenario::new("Cards an opponent exiles face down from your library count too")
        .interaction(&[ROBBERY])
        .battlefield(P0, &[LAELIA])
        .library(P0, &[ISLAND; 4])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[ROBBERY])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.casts(ROBBERY),
            THEM.x(2),
            Resolve,
            ME.has_cards(Zone::Exile, 2),
            ME.pt(LAELIA, 3, 3),
        ]),
    Scenario::new("A creature you control put into exile gives Laelia nothing")
        .interaction(&[SWORDS])
        .battlefield(P0, &[LAELIA, BEARS, PLAINS])
        .hand(P0, &[SWORDS])
        .actions(&[
            ME.casts(SWORDS),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            stack(0),
            ME.pt(LAELIA, 2, 2),
        ]),
    Scenario::new("Each of two Laelias counts only its own controller's cards")
        .interaction(&[CRYPT])
        .seats(3)
        .battlefield(P0, &[CRYPT, LAELIA])
        .graveyard(P0, &[BEARS])
        .graveyard(P1, &[BEARS])
        .battlefield(P2, &[LAELIA])
        .graveyard(P2, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(CRYPT, 0),
            ME.targets_player(OTHER),
            Resolve,
            stack(1),
            Resolve,
            OTHER.pt(LAELIA, 3, 3),
            ME.pt(LAELIA, 2, 2),
        ]),
    Scenario::new("A card exiled from the shared graveyard leaves every player's graveyard")
        .interaction(&[CRYPT])
        .shared()
        .battlefield(P0, &[LAELIA])
        .shared_graveyard(&[ISLAND, BEARS])
        .battlefield(P1, &[CRYPT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.activates(CRYPT, 0),
            THEM.targets_player(THEM),
            Resolve,
            ME.pt(LAELIA, 3, 3),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(LAELIA, EXILED)];
