//! Abilities linked to the cards one permanent exiled ([CR 607.2a]) that both faces of a
//! transforming card read: Azor's Gateway and Profane Procession. Also the cards that Induced
//! Amnesia exiles face down with one ability and returns with another.
//!
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a

use vellum_card::{Colors, ManaColor};
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const GATEWAY: &str = names::AZORS_GATEWAY;
const SANCTUM: &str = names::SANCTUM_OF_THE_SUN;
const PROCESSION: &str = names::PROFANE_PROCESSION;
const TOMB: &str = names::TOMB_OF_THE_DUSK_ROSE;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const DIVINATION: &str = names::DIVINATION;
const WRATH: &str = names::WRATH_OF_GOD;
const AMNESIA: &str = names::INDUCED_AMNESIA;
const DISENCHANT: &str = names::DISENCHANT;
const BOOMERANG: &str = names::BOOMERANG;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;

/// The 1/1 token that Invasion Reinforcements creates.
const ALLY: &str = "Ally Token";

/// "If cards with five or more different mana values are exiled with Azor's Gateway", a land's
/// mana value of 0 among them, and Sanctum of the Sun's "X mana of any one color".
pub const FIVE_MANA_VALUES: &[Scenario] = &[
    Scenario::new("A fifth mana value gains 5 life and transforms Azor's Gateway")
        .interaction(&[WRATH, BOLT, DIVINATION])
        .permanents(
            P0,
            &[Permanent::new(GATEWAY).exiled_with(&[FOREST, BOLT, COUNTERSPELL, DIVINATION])],
        )
        .battlefield(P0, &[PLAINS])
        .hand(P0, &[WRATH])
        .library(P0, &[FOREST; 3])
        .actions(&[
            ME.activates(GATEWAY, 0),
            Resolve,
            ME.picks(WRATH),
            ME.life(25),
            ME.controls(SANCTUM, 1),
            ME.tapped(SANCTUM, 0),
            ME.activates(SANCTUM, 0),
            ME.chooses_color(Colors::BLACK),
            ME.mana(ManaColor::Black, 25),
        ]),
    Scenario::new("A repeated mana value does not count toward Azor's Gateway's five")
        .interaction(&[BOLT, DIVINATION])
        .permanents(
            P0,
            &[Permanent::new(GATEWAY).exiled_with(&[FOREST, BOLT, COUNTERSPELL, DIVINATION])],
        )
        .battlefield(P0, &[PLAINS])
        .hand(P0, &[BOLT])
        .library(P0, &[FOREST; 3])
        .actions(&[
            ME.activates(GATEWAY, 0),
            Resolve,
            ME.picks(BOLT),
            ME.life(20),
            ME.controls(SANCTUM, 0),
            ME.tapped(GATEWAY, 1),
            ME.has_cards(Zone::Exile, 5),
        ]),
];

/// "If there are three or more cards exiled with Profane Procession, transform it", and the
/// Tomb's "a creature card exiled with this permanent".
pub const THREE_CARDS: &[Scenario] = &[
    Scenario::new("The third card exiled transforms Profane Procession, and the Tomb returns one")
        .interaction(&[BOLT])
        .permanents(
            P0,
            &[Permanent::new(PROCESSION).exiled_with(&[BOLT, FOREST])],
        )
        .battlefield(
            P0,
            &[
                PLAINS,
                PLAINS,
                ISLAND,
                FOREST,
                FOREST,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                PLAINS,
                FOREST,
            ],
        )
        .exile(P0, &[ELK])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(PROCESSION, 0),
            Resolve,
            ME.controls(TOMB, 1),
            ME.activates(TOMB, 1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Exile, ELK, 1),
        ]),
    Scenario::new("An exiled token does not count toward Profane Procession's three")
        .interaction(&[names::INVASION_REINFORCEMENTS, BOLT])
        .permanents(
            P0,
            &[Permanent::new(PROCESSION).exiled_with(&[BOLT, FOREST])],
        )
        .battlefield(P0, &[PLAINS, names::SWAMP, FOREST, FOREST, FOREST])
        .permanents(P1, &[Permanent::token(ALLY)])
        .graveyard(P1, &[names::INVASION_REINFORCEMENTS])
        .actions(&[
            ME.activates(PROCESSION, 0),
            Resolve,
            ME.controls(PROCESSION, 1),
            ME.controls(TOMB, 0),
        ]),
    Scenario::new("A second activation exiles for the Tomb and does not transform it back")
        .interaction(&[BOLT])
        .permanents(
            P0,
            &[Permanent::new(PROCESSION).exiled_with(&[BOLT, FOREST])],
        )
        .battlefield(
            P0,
            &[
                PLAINS,
                PLAINS,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .battlefield(P1, &[BEARS, ELK])
        .actions(&[
            ME.activates(PROCESSION, 0),
            ME.targets(BEARS),
            ME.activates(PROCESSION, 0),
            ME.targets(ELK),
            stack(2),
            Resolve,
            ME.controls(TOMB, 1),
            Resolve,
            ME.controls(TOMB, 1),
            THEM.has_cards(Zone::Exile, 2),
        ]),
];

/// "Exiles all cards from their hand face down, then draws that many cards", and the cards'
/// return when Induced Amnesia is put into a graveyard.
pub const HAND_FOR_HAND: &[Scenario] = &[
    Scenario::new("Induced Amnesia trades a hand for new cards and gives it back when destroyed")
        .interaction(&[DISENCHANT, BOLT])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, PLAINS, PLAINS])
        .hand(P0, &[AMNESIA, DISENCHANT])
        .hand(P1, &[BOLT, BOLT])
        .library(P1, &[FOREST; 4])
        .actions(&[
            ME.casts(AMNESIA),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.has_cards(Zone::Exile, 2),
            THEM.has_cards(Zone::Hand, 2),
            THEM.has(Zone::Hand, BOLT, 0),
            ME.casts(DISENCHANT),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, BOLT, 2),
            THEM.has_cards(Zone::Hand, 4),
            THEM.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("Induced Amnesia destroyed before its ability resolves keeps the hand exiled")
        .interaction(&[DISENCHANT, BOLT])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, PLAINS, PLAINS])
        .hand(P0, &[AMNESIA, DISENCHANT])
        .hand(P1, &[BOLT, BOLT])
        .library(P1, &[FOREST; 4])
        .actions(&[
            ME.casts(AMNESIA),
            Resolve,
            ME.targets_player(THEM),
            ME.casts(DISENCHANT),
            Resolve,
            Resolve,
            Resolve,
            THEM.has_cards(Zone::Exile, 2),
            THEM.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Induced Amnesia returned to hand leaves the cards exiled for good")
        .interaction(&[BOOMERANG, BOLT])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[AMNESIA, BOOMERANG])
        .hand(P1, &[BOLT])
        .library(P1, &[FOREST; 4])
        .actions(&[
            ME.casts(AMNESIA),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            ME.casts(BOOMERANG),
            ME.targets(AMNESIA),
            Resolve,
            ME.has(Zone::Hand, AMNESIA, 1),
            THEM.has_cards(Zone::Exile, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GATEWAY, FIVE_MANA_VALUES),
    (PROCESSION, THREE_CARDS),
    (AMNESIA, HAND_FOR_HAND),
];
