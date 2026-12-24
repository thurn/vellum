//! Speed ([CR 702.179]) outside the text of a max speed permanent: a max speed ability of a card
//! in a graveyard ([CR 702.178b]), a static ability that reads a speed as the layers apply, and
//! damage to each player who doesn't have max speed. With them, "each opponent who can't" after
//! a sacrifice of their choice.
//!
//! [CR 702.178b]: https://yawgatog.com/resources/magic-rules/#R702178b
//! [CR 702.179]: https://yawgatog.com/resources/magic-rules/#R702179

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, GameFormat, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const SURVEYOR: &str = names::LOXODON_SURVEYOR;
const LIGHTWHEEL: &str = names::LIGHTWHEEL_ENHANCEMENTS;
const SAMUT: &str = names::SAMUT_THE_DRIVING_FORCE;
const BREAKER: &str = names::MOMENTUM_BREAKER;
const OUTPACE: &str = names::OUTPACE_OBLIVION;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
/// Jace, the Mind Sculptor, a noncreature spell for {2}{U}{U}.
const JACE: &str = props::PLANESWALKER.card;
const FLIER: &str = props::FLIER.card;
const SWAMPS: &[&str] = &[names::SWAMP, names::SWAMP];
const MOUNTAINS: &[&str] = &[names::MOUNTAIN; 5];
const FORESTS: &[&str] = &[names::FOREST; 3];

/// "Max speed — {3}, Exile this card from your graveyard: Draw a card."
const GRAVEYARD_ABILITY: &[Scenario] = &[
    Scenario::new("At max speed Loxodon Surveyor is exiled from the graveyard to draw a card")
        .battlefield(P0, FORESTS)
        .graveyard(P0, &[SURVEYOR])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .speed(P0, 4)
        .actions(&[
            ME.can_activate(SURVEYOR, true),
            ME.activates(SURVEYOR, 1),
            ME.has(Zone::Exile, SURVEYOR, 1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
            ME.tapped(names::FOREST, 3),
        ]),
    Scenario::new("At speed 3 Loxodon Surveyor's graveyard ability can't be activated")
        .battlefield(P0, FORESTS)
        .graveyard(P0, &[SURVEYOR])
        // A land to play, so that the player has priority with something to do.
        .hand(P0, &[names::ISLAND])
        // Speed 4 is the opponent's, and each player's speed is their own.
        .speed(P0, 3)
        .speed(P1, 4)
        .actions(&[ME.can_activate(SURVEYOR, false)]),
];

const fn castable(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Graveyard,
        card: LIGHTWHEEL,
        available,
    })
}

/// "Max speed — You may cast this card from your graveyard."
const GRAVEYARD_CAST: &[Scenario] = &[
    Scenario::new("At max speed Lightwheel Enhancements is cast from the graveyard")
        .battlefield(P0, &[names::PLAINS, BEARS])
        .battlefield(P1, &[SAMBAR])
        .graveyard(P0, &[LIGHTWHEEL])
        .speed(P0, 4)
        .actions(&[
            castable(true),
            ME.casts(LIGHTWHEEL),
            ME.targets(BEARS),
            Resolve,
            ME.controls(LIGHTWHEEL, 1),
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("At speed 3 Lightwheel Enhancements can't be cast from the graveyard")
        .battlefield(P0, &[names::PLAINS, BEARS])
        .graveyard(P0, &[LIGHTWHEEL])
        // A land to play, so that the player has priority with something to do.
        .hand(P0, &[names::ISLAND])
        .speed(P0, 3)
        .speed(P1, 4)
        .actions(&[castable(false)]),
];

/// "Other creatures you control get +X/+0, where X is your speed."
const SPEED_IN_THE_LAYERS: &[Scenario] = &[
    Scenario::new("Samut's other creatures get her controller's speed, which rises in the turn")
        .battlefield(P0, &[SAMUT, FLIER])
        .battlefield(P1, &[SAMBAR])
        .speed(P0, 2)
        .speed(P1, 4)
        .actions(&[
            ME.pt(SAMUT, 4, 5),
            ME.pt(FLIER, 5, 1),
            THEM.pt(SAMBAR, 2, 1),
            ME.attacks_with(FLIER),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            ME.speed(3),
            ME.pt(FLIER, 6, 1),
        ]),
    Scenario::new("Samut's other creatures get +1/+0 once her controller's speed becomes 1")
        .battlefield(P0, &[SAMUT, BEARS])
        .actions(&[ME.speed(1), ME.pt(BEARS, 3, 2)]),
    Scenario::new("Samut lowers a noncreature spell's generic mana by her controller's speed")
        .battlefield(P0, &[SAMUT, names::ISLAND, names::ISLAND])
        .hand(P0, &[JACE])
        .speed(P0, 2)
        .actions(&[
            ME.casts(JACE),
            ME.tapped(names::ISLAND, 2),
            Resolve,
            ME.controls(JACE, 1),
        ]),
];

/// A three-seat Commander game in P0's first turn, as the module for multiplayer games sets up.
const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
    .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
    .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
    .interaction(&[
        names::ADELINE_RESPLENDENT_CATHAR,
        names::URZA_LORD_HIGH_ARTIFICER,
        names::REKI_THE_HISTORY_OF_KAMIGAWA,
    ]);

/// "Each opponent sacrifices a creature or Vehicle of their choice. Each opponent who can't
/// discards a card."
const CANT_SACRIFICE: &[Scenario] = &[
    Scenario::new("An opponent who sacrifices to Momentum Breaker discards nothing")
        .battlefield(P0, SWAMPS)
        .hand(P0, &[BREAKER])
        .battlefield(P1, &[BEARS])
        .hand(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(BREAKER),
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("An opponent with nothing to sacrifice to Momentum Breaker discards a card")
        .battlefield(P0, &[names::SWAMP, names::SWAMP, BEARS])
        .hand(P0, &[BREAKER, names::MOUNTAIN])
        .battlefield(P1, &[names::FOREST])
        .hand(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(BREAKER),
            Resolve,
            Resolve,
            THEM.controls(names::FOREST, 1),
            THEM.has(Zone::Graveyard, names::ISLAND, 1),
            ME.controls(BEARS, 1),
            ME.has(Zone::Hand, names::MOUNTAIN, 1),
        ]),
    POD.titled("Only the opponent who can't sacrifice to Momentum Breaker discards")
        .battlefield(P0, SWAMPS)
        .hand(P0, &[BREAKER])
        .battlefield(P1, &[BEARS])
        .hand(P1, &[names::ISLAND])
        .hand(P2, &[names::FOREST])
        .actions(&[
            ME.casts(BREAKER),
            Resolve,
            Resolve,
            Player(P1).has(Zone::Graveyard, BEARS, 1),
            Player(P1).has(Zone::Hand, names::ISLAND, 1),
            Player(P2).has(Zone::Graveyard, names::FOREST, 1),
        ]),
];

/// "It deals 2 damage to each player who doesn't have max speed."
const NOT_AT_MAX_SPEED: &[Scenario] = &[
    Scenario::new("Outpace Oblivion spares its controller at max speed and damages the opponent")
        .battlefield(P0, &[OUTPACE, names::MOUNTAIN, names::MOUNTAIN])
        .speed(P0, 4)
        .speed(P1, 3)
        .actions(&[
            ME.activates(OUTPACE, 2),
            Resolve,
            ME.life(20),
            THEM.life(18),
        ]),
    Scenario::new(
        "Outpace Oblivion damages its controller below max speed and not an opponent at it",
    )
    .battlefield(P0, &[OUTPACE, names::MOUNTAIN, names::MOUNTAIN])
    .speed(P0, 3)
    .speed(P1, 4)
    .actions(&[
        ME.activates(OUTPACE, 2),
        Resolve,
        ME.life(18),
        THEM.life(20),
    ]),
    POD.titled("Outpace Oblivion damages an opponent with no speed and spares one at max speed")
        .battlefield(P0, MOUNTAINS)
        .hand(P0, &[OUTPACE])
        .speed(P1, 4)
        .actions(&[
            ME.casts(OUTPACE),
            Resolve,
            Resolve,
            ME.activates(OUTPACE, 2),
            Resolve,
            ME.life(38),
            Player(P1).life(40),
            Player(P2).life(38),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SURVEYOR, GRAVEYARD_ABILITY),
    (LIGHTWHEEL, GRAVEYARD_CAST),
    (SAMUT, SPEED_IN_THE_LAYERS),
    (BREAKER, CANT_SACRIFICE),
    (OUTPACE, NOT_AT_MAX_SPEED),
];
