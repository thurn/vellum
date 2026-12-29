//! Scenarios for paying a cost by choosing and unattaching an attached permanent from the
//! ability's source ([`vellum_card::CostPart::UnattachFromSource`]) and dividing damage equal to
//! its mana value (CR 701.3d, CR 602.1, CR 601.2b–f).

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const CAP: &str = names::CAPTAIN_AMERICA_FIRST_AVENGER;
const SPLITTER: &str = names::BONESPLITTER;
const MORNINGSTAR: &str = names::VULSHOK_MORNINGSTAR;
const DISENCHANT: &str = names::DISENCHANT;
const UNSUMMON: &str = names::UNSUMMON;
const BEARS: &str = props::GREEN_CREATURE.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;

/// Unattaching one of two attached Equipment with different mana values divides that Equipment's
/// mana value among the chosen targets, while the other Equipment remains attached.
pub const UNATTACH_FROM_SOURCE: &[Scenario] = &[
    Scenario::new(
        "Unattaching the higher-mana-value Equipment divides its mana value among two targets",
    )
    .interaction(&[SPLITTER, MORNINGSTAR])
    .battlefield(
        P0,
        &[
            CAP,
            SPLITTER,
            MORNINGSTAR,
            PLAINS,
            PLAINS,
            PLAINS,
            PLAINS,
            PLAINS,
            PLAINS,
        ],
    )
    .battlefield(P1, &[BEARS])
    .actions(&[
        // Equip both Bonesplitter (+2/+0, MV 1) and Vulshok Morningstar (+2/+2, MV 2).
        ME.activates(SPLITTER, 1),
        Resolve,
        ME.activates(MORNINGSTAR, 1),
        Resolve,
        ME.pt(CAP, 8, 6),
        // Throw Vulshok Morningstar (MV 2) for 1 to Bears and 1 to opponent.
        ME.activates(CAP, 0),
        ME.picks(MORNINGSTAR),
        ME.target_count(2),
        ME.targets(BEARS),
        ME.targets_player(THEM),
        Resolve,
        // Morningstar is unattached (+2/+2 gone), Bonesplitter stays (+2/+0 -> 6/4).
        ME.pt(CAP, 6, 4),
        THEM.controls(BEARS, 1),
        THEM.life(19),
    ]),
    Scenario::new(
        "Destroying the unattached Equipment in response does not change the announced damage",
    )
    .interaction(&[MORNINGSTAR, DISENCHANT])
    .battlefield(
        P0,
        &[CAP, MORNINGSTAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
    )
    .battlefield(P1, &[PLAINS, PLAINS])
    .hand(P1, &[DISENCHANT])
    .actions(&[
        ME.activates(MORNINGSTAR, 1),
        Resolve,
        ME.activates(CAP, 0),
        ME.target_count(1),
        ME.targets_player(THEM),
        THEM.casts(DISENCHANT),
        Resolve,
        ME.has(Zone::Graveyard, MORNINGSTAR, 1),
        THEM.life(18),
    ]),
    Scenario::new("Removing one target before resolution discards its share rather than moving it")
        .interaction(&[MORNINGSTAR, UNSUMMON])
        .battlefield(
            P0,
            &[CAP, MORNINGSTAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .battlefield(P1, &[BEARS, ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.activates(MORNINGSTAR, 1),
            Resolve,
            ME.activates(CAP, 0),
            ME.target_count(2),
            ME.targets(BEARS),
            ME.targets_player(THEM),
            THEM.casts(UNSUMMON),
            THEM.targets(BEARS),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.life(19),
        ]),
    Scenario::new(
        "Beginning of combat trigger attaches an Equipment you control to Captain America",
    )
    .interaction(&[SPLITTER])
    .battlefield(P0, &[CAP, SPLITTER])
    .actions(&[
        ME.pt(CAP, 4, 4),
        ME.target_count(1),
        Resolve,
        ME.pt(CAP, 6, 4),
    ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(CAP, UNATTACH_FROM_SOURCE)];
