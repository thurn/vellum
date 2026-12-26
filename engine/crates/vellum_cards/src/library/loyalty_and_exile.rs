//! Copiable starting loyalty and the cards exiled with one instance of a permanent.

use vellum_card::{Castings, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const JACE: &str = names::JACE_MIRROR_MAGE;
const APPARITION: &str = names::SKYCLAVE_APPARITION;
const VALAKUT: &str = names::VALAKUT_EXPLORATION;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOUNCE: &str = names::UNSUMMON;
const ILLUSION: &str = "Illusion Token";
const COPY: &str = names::CLEVER_IMPERSONATOR;
const KICK: Action = Action::Cast {
    player: P0,
    card: JACE,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

const LOYALTY: &[Scenario] = &[
    Scenario::new("A draw above the remaining loyalty removes every counter")
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[JACE])
        .library(P0, &[names::AIR_ELEMENTAL])
        .actions(&[
            ME.casts(JACE),
            Resolve,
            ME.activates(JACE, 2),
            Resolve,
            ME.has(Zone::Hand, names::AIR_ELEMENTAL, 1),
            ME.has(Zone::Graveyard, JACE, 1),
        ]),
    Scenario::new("A kicked planeswalker and its nonlegendary token stay together")
        .battlefield(P0, &[ISLAND; 5])
        .hand(P0, &[JACE])
        .actions(&[
            KICK,
            Resolve,
            ME.has_loyalty(JACE, 4),
            Resolve,
            ME.controls(JACE, 2),
            stack(0),
        ]),
    // The original leaves before its trigger resolves. Only the token can be copied.
    Scenario::new("A copy of the token also starts with one loyalty")
        .interaction(&[names::BOOMERANG, COPY])
        .battlefield(P0, &[ISLAND; 9])
        // A second response keeps priority open between the spell and the trigger.
        .hand(P0, &[JACE, names::BOOMERANG, names::BOOMERANG])
        .battlefield(P1, &[ISLAND; 4])
        .hand(P1, &[COPY])
        .library(P1, &[FOREST; 2])
        .actions(&[
            KICK,
            Resolve,
            ME.casts(names::BOOMERANG),
            ME.targets(JACE),
            Resolve,
            stack(1),
            ME.has(Zone::Hand, JACE, 1),
            Resolve,
            ME.has_loyalty(JACE, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(COPY),
            Resolve,
            THEM.picks_up_to(JACE),
            THEM.has_loyalty(JACE, 1),
        ]),
    Scenario::new("The revealed draw costs loyalty equal to its mana value")
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[JACE])
        .library(P0, &[BEARS])
        .actions(&[
            ME.casts(JACE),
            Resolve,
            stack(0),
            ME.activates(JACE, 2),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.has_loyalty(JACE, 2),
        ]),
    Scenario::new("A revealed land costs no loyalty")
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[JACE])
        .library(P0, &[FOREST])
        .actions(&[
            ME.casts(JACE),
            Resolve,
            ME.activates(JACE, 2),
            Resolve,
            ME.has(Zone::Hand, FOREST, 1),
            ME.has_loyalty(JACE, 4),
        ]),
    Scenario::new("A replacement draw supplies no card to reveal")
        .interaction(&[names::TEFERIS_AGELESS_INSIGHT])
        .battlefield(
            P0,
            &[ISLAND, ISLAND, ISLAND, names::TEFERIS_AGELESS_INSIGHT],
        )
        .hand(P0, &[JACE])
        .library(P0, &[BEARS, BEARS])
        .actions(&[
            ME.casts(JACE),
            Resolve,
            ME.activates(JACE, 2),
            Resolve,
            ME.has(Zone::Hand, BEARS, 2),
            ME.has_loyalty(JACE, 4),
        ]),
];

const LINKED: &[Scenario] = &[
    Scenario::new("Two linked cards of one owner give one Illusion of their total mana value")
        .interaction(&[BOUNCE, names::LLANOWAR_ELVES])
        .permanents(
            P0,
            &[
                Permanent::new(APPARITION).exiled_with(&[BEARS, names::LLANOWAR_ELVES]),
                Permanent::new(ISLAND),
            ],
        )
        .hand(P0, &[BOUNCE])
        .actions(&[
            ME.casts(BOUNCE),
            Resolve,
            Resolve,
            ME.controls(ILLUSION, 1),
            ME.token_pt(ILLUSION, 3, 3),
        ]),
    Scenario::new("A shared deck still has an owner for a card in exile")
        .interaction(&[BOUNCE])
        .shared()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[APPARITION, BOUNCE])
        .actions(&[
            ME.casts(APPARITION),
            Resolve,
            ME.target_count(1),
            Resolve,
            ME.casts(BOUNCE),
            Resolve,
            Resolve,
            THEM.token_pt(ILLUSION, 2, 2),
        ]),
    Scenario::new("The owner of the exiled card creates a token of its mana value")
        .interaction(&[BOUNCE])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[APPARITION, BOUNCE])
        .actions(&[
            ME.casts(APPARITION),
            Resolve,
            ME.target_count(1),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            ME.casts(BOUNCE),
            Resolve,
            Resolve,
            THEM.token_pt(ILLUSION, 2, 2),
        ]),
    Scenario::new("The owner gets the Illusion after giving the permanent away")
        .interaction(&[BOUNCE, names::HARMLESS_OFFERING])
        .battlefield(
            P0,
            &[
                BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS, PLAINS, ISLAND,
            ],
        )
        .hand(P0, &[names::HARMLESS_OFFERING, APPARITION, BOUNCE])
        .actions(&[
            ME.casts(names::HARMLESS_OFFERING),
            ME.targets(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            ME.casts(APPARITION),
            Resolve,
            ME.target_count(1),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.casts(BOUNCE),
            Resolve,
            Resolve,
            ME.token_pt(ILLUSION, 2, 2),
            THEM.controls(ILLUSION, 0),
        ]),
    Scenario::new("Leaving before exile makes no token and the target is still exiled")
        .interaction(&[BOUNCE])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[APPARITION, BOUNCE])
        .actions(&[
            ME.casts(APPARITION),
            Resolve,
            ME.target_count(1),
            ME.casts(BOUNCE),
            ME.targets(APPARITION),
            Resolve,
            Resolve,
            THEM.controls(ILLUSION, 0),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.controls(ILLUSION, 0),
        ]),
    Scenario::new("A card moved before departure gives no Illusion")
        .interaction(&[BOUNCE, names::RIFTSWEEPER])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, FOREST, FOREST, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[APPARITION, names::RIFTSWEEPER, BOUNCE])
        .actions(&[
            ME.casts(APPARITION),
            Resolve,
            ME.target_count(1),
            Resolve,
            ME.casts(names::RIFTSWEEPER),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, BEARS, 0),
            ME.casts(BOUNCE),
            ME.targets(APPARITION),
            Resolve,
            Resolve,
            THEM.controls(ILLUSION, 0),
        ]),
    // CR 607.2a limits the link to cards still in exile as the leave trigger resolves.
    Scenario::new("A card shuffled away in response to the leave trigger gives no Illusion")
        .interaction(&[BOUNCE, names::RIFTSWEEPER, names::LEYLINE_OF_ANTICIPATION])
        .battlefield(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                ISLAND,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                names::LEYLINE_OF_ANTICIPATION,
            ],
        )
        .battlefield(P1, &[BEARS])
        // A second response lets us check exile before the leave trigger resolves.
        .hand(
            P0,
            &[APPARITION, BOUNCE, names::RIFTSWEEPER, names::RIFTSWEEPER],
        )
        .actions(&[
            ME.casts(APPARITION),
            Resolve,
            ME.target_count(1),
            Resolve,
            ME.casts(BOUNCE),
            Resolve,
            ME.casts(names::RIFTSWEEPER),
            Resolve,
            Resolve,
            stack(1),
            THEM.has(Zone::Exile, BEARS, 0),
            Resolve,
            THEM.controls(ILLUSION, 0),
        ]),
    Scenario::new("A recast permanent has no link to the old exiled card")
        .interaction(&[BOUNCE, names::LLANOWAR_ELVES])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, ISLAND, ISLAND,
            ],
        )
        .battlefield(P1, &[BEARS, names::LLANOWAR_ELVES])
        .hand(P0, &[APPARITION, BOUNCE, BOUNCE])
        .actions(&[
            ME.casts(APPARITION),
            Resolve,
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            ME.casts(BOUNCE),
            ME.targets(APPARITION),
            Resolve,
            Resolve,
            ME.casts(APPARITION),
            Resolve,
            ME.target_count(0),
            Resolve,
            ME.casts(BOUNCE),
            ME.targets(APPARITION),
            Resolve,
            Resolve,
            THEM.controls(ILLUSION, 1),
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
];

const LANDFALL: &[Scenario] = &[
    POD.titled("A single landfall card deals damage to both opponents")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[VALAKUT])
        .hand(P0, &[MOUNTAIN])
        .library(P0, &[PLAINS])
        .actions(&[
            ME.plays(MOUNTAIN),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.life(40),
            THEM.life(39),
            Player(P2).life(39),
        ]),
    Scenario::new("A replacement that keeps the card in exile prevents the damage")
        .interaction(&[names::REST_IN_PEACE])
        .battlefield(P0, &[VALAKUT, names::REST_IN_PEACE])
        .hand(P0, &[FOREST])
        .library(P0, &[BEARS])
        .actions(&[
            ME.plays(FOREST),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("A pending end step trigger outlasts the enchantment")
        .interaction(&[names::NATURALIZE])
        .battlefield(P0, &[VALAKUT, FOREST])
        .hand(P0, &[FOREST, names::NATURALIZE])
        .library(P0, &[BEARS])
        .actions(&[
            ME.plays(FOREST),
            Resolve,
            advance_to(1, TurnStep::End),
            ME.casts(names::NATURALIZE),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(19),
        ]),
    Scenario::new("Playing the exiled land triggers landfall and only the second card moves")
        .interaction(&[names::EXPLORATION])
        .battlefield(P0, &[VALAKUT, names::EXPLORATION])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, BEARS])
        .actions(&[
            ME.plays(FOREST),
            Resolve,
            ME.plays(ISLAND),
            Resolve,
            ME.controls(ISLAND, 1),
            ME.has(Zone::Exile, BEARS, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(19),
        ]),
    Scenario::new("Two landfall triggers leave two cards for one damage event")
        .interaction(&[names::EXPLORATION])
        .battlefield(P0, &[VALAKUT, names::EXPLORATION])
        .hand(P0, &[FOREST, FOREST])
        .library(P0, &[BEARS, ISLAND])
        .actions(&[
            ME.plays(FOREST),
            Resolve,
            ME.plays(FOREST),
            Resolve,
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Graveyard, 2),
            THEM.life(18),
        ]),
    Scenario::new("A spell played in response leaves one card to count")
        .interaction(&[names::EXPLORATION, names::LIGHTNING_BOLT])
        .battlefield(P0, &[VALAKUT, names::EXPLORATION])
        .hand(P0, &[MOUNTAIN, FOREST])
        .library(P0, &[BEARS, names::LIGHTNING_BOLT])
        .actions(&[
            ME.plays(MOUNTAIN),
            Resolve,
            ME.plays(FOREST),
            Resolve,
            advance_to(1, TurnStep::End),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(16),
        ]),
    Scenario::new("The play permission outlasts the enchantment")
        .interaction(&[names::NATURALIZE])
        .battlefield(P0, &[VALAKUT, FOREST, FOREST, FOREST])
        .hand(P0, &[FOREST, names::NATURALIZE])
        .library(P0, &[BEARS])
        .actions(&[
            ME.plays(FOREST),
            Resolve,
            ME.casts(names::NATURALIZE),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            advance_to(1, TurnStep::End),
            stack(0),
            THEM.life(20),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(JACE, LOYALTY), (APPARITION, LINKED), (VALAKUT, LANDFALL)];
