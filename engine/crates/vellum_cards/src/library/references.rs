//! Scenarios for what an ability names other than its own source and its targets: the
//! permanent a sacrificed Aura was attached to
//! ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)), an Aura's own card in
//! the graveyard ([CR 400.7f](https://yawgatog.com/resources/magic-rules/#R4007f)), and the
//! permanent whose effect gave an object the ability
//! ([CR 201.5a](https://yawgatog.com/resources/magic-rules/#R2015a)).

use vellum_card::Zone;
use vellum_engine::DecisionKind;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM};

use crate::{names, props};

const PATH: &str = names::PATH_TO_REDEMPTION;
const DESTINY: &str = names::AVATAR_DESTINY;
const BOOMERANG: &str = names::TRUSTY_BOOMERANG;
const BALLAD: &str = names::ZERO_POINT_BALLAD;
const BEARS: &str = props::GREEN_CREATURE.card;
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
const BOUNCE: &str = props::REMOVAL.card;
const BOLT: &str = names::LIGHTNING_BOLT;
const ALLY: &str = "Ally Token";

/// "Sacrifice this Aura: Exile enchanted creature."
const SACRIFICED: &[Scenario] = &[
    Scenario::new("An Aura sacrificed for its ability exiles the creature it was on")
        .battlefield(P0, &[names::PLAINS; 7])
        .battlefield(P1, &[BEARS, WATCHWOLF])
        .hand(P0, &[PATH])
        .actions(&[
            ME.casts(PATH),
            ME.targets(BEARS),
            Resolve,
            ME.activates(PATH, 2),
            ME.has(Zone::Graveyard, PATH, 1),
            THEM.controls(BEARS, 1),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.controls(WATCHWOLF, 1),
            ME.controls(ALLY, 1),
        ]),
    // The creature is a new object in its owner's hand (see CR 400.7), so nothing is exiled.
    Scenario::new("An Aura sacrificed for its ability exiles nothing once the creature left")
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[PATH, BOUNCE])
        .actions(&[
            ME.casts(PATH),
            Resolve,
            ME.activates(PATH, 2),
            ME.casts(BOUNCE),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            Resolve,
            ME.controls(ALLY, 1),
        ]),
];

/// "When enchanted creature dies, ... Return this card to its owner's hand".
const ITS_CARD: &[Scenario] = &[
    Scenario::new("An Aura returns its own card when the enchanted creature dies")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::MOUNTAIN,
                BEARS,
            ],
        )
        .hand(P0, &[DESTINY, BOLT])
        .graveyard(P0, &[props::FLIER.card])
        .library(P0, &[WATCHWOLF, names::PLAINS, names::ISLAND, names::SWAMP])
        .actions(&[
            ME.casts(DESTINY),
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.has_subtype(BEARS, vellum_card::Subtype::Avatar, true),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.yes(),
            // Its power as it last existed on the battlefield was 3.
            ME.library_top(&[names::SWAMP]),
            ME.controls(WATCHWOLF, 1),
            ME.has(Zone::Hand, DESTINY, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.tapped(WATCHWOLF, 0),
        ]),
    Scenario::new("An Aura returns its own card with no creature card taken")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::MOUNTAIN,
                BEARS,
            ],
        )
        .hand(P0, &[DESTINY, BOLT])
        .library(P0, &[WATCHWOLF, names::PLAINS, names::SWAMP])
        .actions(&[
            ME.casts(DESTINY),
            Resolve,
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, WATCHWOLF, 1),
            ME.has(Zone::Hand, DESTINY, 1),
        ]),
];

/// "Equipped creature has '... Return Trusty Boomerang to its owner's hand.'"
const GRANTER: &[Scenario] = &[
    Scenario::new("A granted ability returns the Equipment that granted it")
        .battlefield(P0, &[names::PLAINS, names::PLAINS, BOOMERANG, BEARS])
        .battlefield(P1, &[WATCHWOLF])
        .actions(&[
            ME.activates(BOOMERANG, 1),
            Resolve,
            Action::activate_granted(P0, BEARS, 0),
            ME.targets(WATCHWOLF),
            Resolve,
            THEM.tapped(WATCHWOLF, 1),
            ME.has(Zone::Hand, BOOMERANG, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("With two of an Equipment attached, a granted ability returns one of them")
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                BOOMERANG,
                BOOMERANG,
                BEARS,
            ],
        )
        .battlefield(P1, &[WATCHWOLF])
        .actions(&[
            ME.activates(BOOMERANG, 1),
            Resolve,
            ME.activates(BOOMERANG, 1),
            Resolve,
            Action::activate_granted(P0, BEARS, 0),
            ME.targets(WATCHWOLF),
            Resolve,
            THEM.tapped(WATCHWOLF, 1),
            ME.has(Zone::Hand, BOOMERANG, 1),
            ME.controls(BOOMERANG, 1),
        ]),
];

/// "Destroy all creatures with toughness X or less. You lose X life. If X is 6 or more, return a
/// creature card put into a graveyard this way to the battlefield under your control." The life
/// lost between does not hide what the destroying did ([CR 400.7j]), and a token destroyed is no
/// card.
///
/// [CR 400.7j]: https://yawgatog.com/resources/magic-rules/#R4007j
const DESTROYED: &[Scenario] = &[
    Scenario::new("a card destroyed two instructions before returns under your control")
        .battlefield(P0, &[names::SWAMP; 7])
        .graveyard(P0, &[BEARS])
        .hand(P0, &[BALLAD])
        .battlefield(P1, &[WATCHWOLF, BEARS])
        .actions(&[
            ME.casts(BALLAD),
            ME.x(6),
            Resolve,
            // The card already in a graveyard is not a choice.
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(WATCHWOLF),
            ME.life(14),
            ME.controls(WATCHWOLF, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("with X less than 6 no destroyed card returns, and a bigger creature stays")
        .battlefield(P0, &[names::SWAMP; 3])
        .hand(P0, &[BALLAD])
        .battlefield(P1, &[WATCHWOLF, BEARS])
        .actions(&[
            ME.casts(BALLAD),
            ME.x(2),
            Resolve,
            ME.life(18),
            THEM.controls(WATCHWOLF, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (PATH, SACRIFICED),
    (DESTINY, ITS_CARD),
    (BOOMERANG, GRANTER),
    (BALLAD, DESTROYED),
];
