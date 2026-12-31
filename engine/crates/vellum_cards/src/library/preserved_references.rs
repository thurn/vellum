//! What an instruction still names after things have changed: the X that sized a token and the
//! token that then deals the damage, the permanent a cost sacrificed, and the card a delayed
//! ability returns.
//!
//! [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h): "if it's no longer in that
//! zone, or if the effect has moved it from a public zone to a hidden zone, the effect uses the
//! object's last known information."

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack, wins};

use crate::{names, props::Prop};

const TORMENT: &str = names::CHAINERS_TORMENT;
const MOON: &str = names::BAD_MOON;
const LIVES: &str = names::PARALLEL_LIVES;
const OMNIVORE: &str = names::THALLID_OMNIVORE;
const ADAPTATION: &str = names::ARCANE_ADAPTATION;
const TIANA: &str = names::TIANA_SHIPS_CARETAKER;
const SCIMITAR: &str = Prop::Equipment;
const VENGEANCE: &str = names::AKROMAS_VENGEANCE;
const DISENCHANT: &str = names::DISENCHANT;
const REGROWTH: &str = names::REGROWTH;
const THRILL: &str = names::THRILL_OF_POSSIBILITY;
const HIJACK: &str = names::HIJACK;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = Prop::GreenCreature;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const MAGE: &str = names::JADE_MAGE;
const HORROR: &str = "Nightmare Horror Token";
const SAPROLING: &str = "Saproling Token";

const LORE_TWO: &[Permanent] = &[Permanent::new(TORMENT).counters(CounterKind::Lore, 2)];

/// The Saga's third chapter: half of 15 rounded up is 8, and the token deals that much whatever
/// its power is by then (see CR 107.3i).
pub const TOKEN_DEALS_ITS_X: &[Scenario] = &[
    Scenario::new("the Nightmare Horror deals the X it was made with, not its power")
        .interaction(&[MOON])
        .life(P0, 15)
        .permanents(P0, LORE_TWO)
        .battlefield(P0, &[MOON])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.token_pt(HORROR, 9, 9),
            ME.life(7),
            THEM.life(20),
        ]),
    Scenario::new("each of two Nightmare Horrors deals X damage")
        .interaction(&[LIVES])
        .life(P0, 15)
        .permanents(P0, LORE_TWO)
        .battlefield(P0, &[LIVES])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[advance_to(3, TurnStep::PrecombatMain), Resolve, wins(THEM)]),
];

/// "If a Saproling was sacrificed this way" reads the sacrificed permanent as it last was.
pub const SACRIFICED_SUBTYPE: &[Scenario] = &[
    Scenario::new("sacrificing a Saproling token gains 2 life")
        .interaction(&[MAGE])
        .battlefield(P0, &[OMNIVORE, MAGE, FOREST, FOREST, FOREST, SWAMP])
        .actions(&[
            ME.activates(MAGE, 0),
            Resolve,
            ME.activates(OMNIVORE, 0),
            ME.picks(SAPROLING),
            Resolve,
            ME.pt(OMNIVORE, 5, 5),
            ME.life(22),
        ]),
    Scenario::new("sacrificing another creature gains no life")
        .battlefield(P0, &[OMNIVORE, BEARS, SWAMP])
        .actions(&[
            ME.activates(OMNIVORE, 0),
            Resolve,
            ME.pt(OMNIVORE, 5, 5),
            ME.life(20),
        ]),
    Scenario::new("a creature that was a Saproling as it was sacrificed counts")
        .interaction(&[ADAPTATION])
        .battlefield(P0, &[OMNIVORE, BEARS, SWAMP, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[ADAPTATION])
        .actions(&[
            ME.casts(ADAPTATION),
            Resolve,
            ME.chooses_named("Saproling"),
            ME.activates(OMNIVORE, 0),
            Resolve,
            ME.life(22),
        ]),
    Scenario::new("the life is gained though Thallid Omnivore has left")
        .interaction(&[BOLT, MAGE])
        .battlefield(P0, &[OMNIVORE, MAGE, FOREST, FOREST, FOREST, SWAMP])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.activates(MAGE, 0),
            Resolve,
            ME.activates(OMNIVORE, 0),
            ME.picks(SAPROLING),
            THEM.casts(BOLT),
            THEM.targets(OMNIVORE),
            Resolve,
            ME.controls(OMNIVORE, 0),
            ME.life(22),
        ]),
];

/// The delayed ability names the card that arrived in the graveyard (see CR 603.7c), and asks
/// whether to return it only as it resolves.
pub const RETURNED_AT_THE_END_STEP: &[Scenario] = &[
    Scenario::new("an Equipment destroyed along with Tiana returns at the next end step")
        .interaction(&[VENGEANCE])
        .battlefield(
            P0,
            &[
                TIANA, SCIMITAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .battlefield(P1, &[SCIMITAR])
        .hand(P0, &[VENGEANCE])
        .actions(&[
            ME.casts(VENGEANCE),
            Resolve,
            ME.has(Zone::Graveyard, SCIMITAR, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, SCIMITAR, 1),
            THEM.has(Zone::Graveyard, SCIMITAR, 1),
        ]),
    Scenario::new("a card that left the graveyard and came back stays there")
        .interaction(&[DISENCHANT, REGROWTH, THRILL])
        .permanents(P0, &[Permanent::new(TIANA).sick()])
        .battlefield(
            P0,
            &[SCIMITAR, PLAINS, PLAINS, FOREST, FOREST, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[DISENCHANT, REGROWTH, THRILL])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(DISENCHANT),
            Resolve,
            Resolve,
            ME.casts(REGROWTH),
            ME.targets(SCIMITAR),
            Resolve,
            // The one card left in hand is what Thrill of Possibility discards.
            ME.casts(THRILL),
            Resolve,
            advance_to(1, TurnStep::End),
            // Nothing is asked, so the ability finishes resolving and leaves the stack.
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, SCIMITAR, 1),
            ME.has(Zone::Hand, SCIMITAR, 0),
        ]),
    Scenario::new("a card put there during an end step waits for the next one")
        .interaction(&[DISENCHANT])
        .permanents(P0, &[Permanent::new(TIANA).sick()])
        .battlefield(P0, &[SCIMITAR, PLAINS, PLAINS])
        .hand(P0, &[DISENCHANT])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::End),
            ME.casts(DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, SCIMITAR, 1),
            advance_to(2, TurnStep::End),
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, SCIMITAR, 1),
        ]),
    Scenario::new("another player's Equipment returns to its owner's hand")
        .interaction(&[HIJACK, DISENCHANT])
        .permanents(P0, &[Permanent::new(TIANA).sick()])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS])
        .battlefield(P1, &[SCIMITAR])
        .hand(P0, &[HIJACK, DISENCHANT])
        .actions(&[
            ME.casts(HIJACK),
            ME.targets(SCIMITAR),
            Resolve,
            ME.casts(DISENCHANT),
            Resolve,
            THEM.has(Zone::Graveyard, SCIMITAR, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Hand, SCIMITAR, 1),
        ]),
];

pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TORMENT, TOKEN_DEALS_ITS_X),
    (OMNIVORE, SACRIFICED_SUBTYPE),
    (TIANA, RETURNED_AT_THE_END_STEP),
];
