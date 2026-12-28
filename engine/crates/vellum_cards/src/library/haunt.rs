//! Haunt ([CR 702.55]): permanent and spell haunt triggers, exile link, death of the haunted
//! permanent (including when it stops being a creature or changes controller), countered and
//! illegal-target spells, exiled-on-resolution spells, graveyard removal in response, non-death
//! zone changes, and living haunt creatures ignoring unrelated deaths.
//!
//! [CR 702.55]: https://yawgatog.com/resources/magic-rules/#R70255

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const THRULL: &str = names::ABSOLVER_THRULL;
const CRY: &str = names::CRY_OF_CONTRITION;
const BEAR: &str = props::GREEN_CREATURE.card;
const FLIER: &str = props::FLIER.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const UNSUMMON: &str = names::UNSUMMON;
const CRYPT: &str = names::TORMODS_CRYPT;
const RIP: &str = names::REST_IN_PEACE;
const SURGE: &str = names::SURGE_OF_SALVATION;
const TREASON: &str = names::ACT_OF_TREASON;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const VIRTUE: &str = names::INTANGIBLE_VIRTUE;
const COPTER: &str = names::SMUGGLERS_COPTER;
const DISENCHANT: &str = names::DISENCHANT;

pub const BY_CARD: &[(&str, &[Scenario])] = &[(THRULL, THRULL_SCENARIOS), (CRY, CRY_SCENARIOS)];

const THRULL_SCENARIOS: &[Scenario] = &[
    // CR 702.55a-c: creature with haunt dies, haunts opponent's creature, and triggers from exile
    // when that creature later dies.
    Scenario::new("haunt creature dies, haunts opponent creature, and triggers when it dies")
        .interaction(&[BOLT, ANTHEM])
        .hand(P0, &[BOLT, BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, THRULL])
        .battlefield(P1, &[BEAR, FLIER, ANTHEM])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(THRULL),
            Resolve,
            // Haunt trigger goes on stack targeting opponent's Bear.
            ME.targets(BEAR),
            Resolve,
            ME.has(Zone::Exile, THRULL, 1),
            ME.has(Zone::Graveyard, THRULL, 0),
            THEM.has(Zone::Battlefield, ANTHEM, 1),
            // Kill the haunted Bear; Absolver Thrull triggers from exile to destroy Anthem.
            ME.casts(BOLT),
            ME.targets(BEAR),
            Resolve,
            Resolve,
            THEM.has(Zone::Battlefield, ANTHEM, 0),
            THEM.has(Zone::Graveyard, ANTHEM, 1),
            ME.has(Zone::Exile, THRULL, 1),
        ]),
    // CR 702.55c: a living creature with haunt on the battlefield does not trigger when another
    // creature dies.
    Scenario::new("living haunt creature does not trigger when another creature dies")
        .interaction(&[BOLT, ANTHEM])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[MOUNTAIN, THRULL])
        .battlefield(P1, &[BEAR, ANTHEM])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEAR),
            Resolve,
            THEM.has(Zone::Graveyard, BEAR, 1),
            THEM.has(Zone::Battlefield, ANTHEM, 1),
        ]),
    // CR 702.55a / CR 400.7: if the dying haunt card is removed from the graveyard before its
    // haunt trigger resolves, it cannot be exiled haunting the target.
    Scenario::new("haunt card removed from graveyard in response does not haunt")
        .interaction(&[BOLT, CRYPT, ANTHEM])
        .hand(P0, &[BOLT, BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, THRULL])
        .battlefield(P1, &[BEAR, FLIER, ANTHEM, CRYPT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(THRULL),
            Resolve,
            ME.targets(BEAR),
            ME.passes(),
            // Opponent exiles P0's graveyard in response to the haunt trigger.
            THEM.activates(CRYPT, 0),
            THEM.targets_player(ME),
            Resolve,
            // Haunt trigger resolves but finds no card in graveyard; Bear is not haunted.
            Resolve,
            ME.has(Zone::Exile, THRULL, 1),
            ME.casts(BOLT),
            ME.targets(BEAR),
            Resolve,
            THEM.has(Zone::Graveyard, BEAR, 1),
            THEM.has(Zone::Battlefield, ANTHEM, 1),
        ]),
    // CR 702.55a / CR 108.4a / CR 113.8: when an opponent steals a haunt creature and it dies,
    // the thief controls the haunt trigger (choosing the target), while the owner controls the
    // later trigger from exile.
    Scenario::new(
        "stolen haunt creature: thief chooses haunt target, owner controls exile trigger",
    )
    .interaction(&[TREASON, BOLT, ANTHEM, VIRTUE])
    .hand(P0, &[BOLT, BOLT])
    .hand(P1, &[TREASON])
    .battlefield(P0, &[MOUNTAIN, MOUNTAIN, THRULL, ANTHEM])
    .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, BEAR, FLIER, VIRTUE])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(TREASON),
        THEM.targets(THRULL),
        Resolve,
        THEM.passes(),
        // P0 kills their own stolen Thrull; P1 (last controller) controls the haunt trigger.
        ME.casts(BOLT),
        ME.targets(THRULL),
        Resolve,
        THEM.targets(BEAR),
        Resolve,
        ME.has(Zone::Exile, THRULL, 1),
        THEM.passes(),
        // P0 kills the haunted Bear; P0 (owner of the exiled Thrull) chooses which enchantment to destroy.
        ME.casts(BOLT),
        ME.targets(BEAR),
        Resolve,
        ME.targets(VIRTUE),
        Resolve,
        THEM.has(Zone::Battlefield, VIRTUE, 0),
        ME.has(Zone::Battlefield, ANTHEM, 1),
    ]),
];

const CRY_SCENARIOS: &[Scenario] = &[
    // CR 702.55a-c: a sorcery with haunt resolves, exiles itself haunting a creature, and triggers
    // again when that creature dies.
    Scenario::new("haunt spell resolves, haunts a creature, and triggers when it dies")
        .interaction(&[BOLT])
        .hand(P0, &[CRY, BOLT])
        .hand(P1, &[FOREST, ISLAND])
        .battlefield(P0, &[SWAMP, MOUNTAIN])
        .battlefield(P1, &[BEAR, FLIER])
        .actions(&[
            ME.casts(CRY),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(FOREST),
            // Spell's haunt trigger targets Bear.
            ME.targets(BEAR),
            Resolve,
            ME.has(Zone::Exile, CRY, 1),
            ME.casts(BOLT),
            ME.targets(BEAR),
            Resolve,
            // Haunted creature died; Cry of Contrition triggers from exile.
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Hand, ISLAND, 0),
            THEM.has(Zone::Graveyard, ISLAND, 1),
        ]),
    // CR 702.55a: a countered haunt spell was not put into a graveyard during its resolution,
    // so it does not haunt.
    Scenario::new("countered haunt spell does not haunt")
        .hand(P0, &[CRY])
        .hand(P1, &[COUNTERSPELL, FOREST])
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[ISLAND, ISLAND, BEAR])
        .actions(&[
            ME.casts(CRY),
            ME.targets_player(THEM),
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, CRY, 1),
            ME.has(Zone::Exile, CRY, 0),
            THEM.has(Zone::Hand, FOREST, 1),
        ]),
    // CR 702.55b: if the haunted creature leaves the battlefield without dying (e.g. returned to
    // hand), the link ends and nothing triggers.
    Scenario::new("haunted creature returned to hand ends the link and triggers nothing")
        .interaction(&[UNSUMMON])
        .hand(P0, &[CRY, UNSUMMON])
        .hand(P1, &[FOREST, ISLAND])
        .battlefield(P0, &[SWAMP, ISLAND])
        .battlefield(P1, &[BEAR, FLIER])
        .actions(&[
            ME.casts(CRY),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(FOREST),
            ME.targets(BEAR),
            Resolve,
            ME.has(Zone::Exile, CRY, 1),
            ME.casts(UNSUMMON),
            ME.targets(BEAR),
            Resolve,
            THEM.has(Zone::Hand, BEAR, 1),
            THEM.has(Zone::Hand, ISLAND, 1),
            ME.has(Zone::Exile, CRY, 1),
        ]),
    // CR 608.2b / CR 702.55a: a haunt spell whose targets are all illegal does not resolve and
    // does not haunt.
    Scenario::new("haunt spell with all illegal targets does not haunt")
        .interaction(&[SURGE])
        .hand(P0, &[CRY])
        .hand(P1, &[SURGE, FOREST])
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[PLAINS, BEAR])
        .actions(&[
            ME.casts(CRY),
            ME.targets_player(THEM),
            THEM.casts(SURGE),
            Resolve,
            ME.has(Zone::Graveyard, CRY, 1),
            ME.has(Zone::Exile, CRY, 0),
            THEM.has(Zone::Hand, FOREST, 1),
        ]),
    // CR 702.55a: a haunt spell that is exiled instead of going to a graveyard as it resolves
    // (e.g. under Rest in Peace) does not trigger haunt.
    Scenario::new("haunt spell exiled as it resolves does not haunt")
        .interaction(&[RIP, BOLT])
        .hand(P0, &[CRY, BOLT])
        .hand(P1, &[FOREST, ISLAND])
        .battlefield(P0, &[SWAMP, MOUNTAIN])
        .battlefield(P1, &[RIP, BEAR])
        .actions(&[
            ME.casts(CRY),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(FOREST),
            // Cry of Contrition was exiled by Rest in Peace, so no haunt trigger fires.
            ME.has(Zone::Exile, CRY, 1),
            ME.casts(BOLT),
            ME.targets(BEAR),
            Resolve,
            THEM.has(Zone::Exile, BEAR, 1),
            THEM.has(Zone::Hand, ISLAND, 1),
        ]),
    // CR 702.55b: "creature it haunts" refers to the haunted object even if it is no longer
    // a creature when it dies (e.g. a Vehicle that stopped being a creature at end of turn).
    Scenario::new("haunted permanent that is no longer a creature still triggers when it dies")
        .interaction(&[COPTER, DISENCHANT])
        .hand(P0, &[CRY, DISENCHANT])
        .hand(P1, &[FOREST, SWAMP])
        .battlefield(P0, &[SWAMP, PLAINS, PLAINS])
        .battlefield(P1, &[COPTER, FLIER])
        .actions(&[
            // Opponent crews Smuggler's Copter on turn 1 so it is a creature when haunted.
            ME.passes(),
            THEM.activates(COPTER, 2),
            Resolve,
            ME.casts(CRY),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(FOREST),
            ME.targets(COPTER),
            Resolve,
            ME.has(Zone::Exile, CRY, 1),
            // Advance to turn 2: Copter is no longer a creature, then Disenchant destroys it.
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            ME.casts(DISENCHANT),
            Resolve,
            // Cry of Contrition still triggers from exile when the noncreature Copter dies.
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(SWAMP),
            THEM.has(Zone::Hand, SWAMP, 0),
            THEM.has(Zone::Graveyard, SWAMP, 1),
        ]),
];
