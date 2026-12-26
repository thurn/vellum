//! A spell's caster can reveal a card of a particular subtype or pay extra mana (see
//! [CR 601.2b] and [CR 601.2f]). The card shown stays in the caster's hand (see [CR 701.20a]).
//!
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a

use crate::names::{
    CHAMPION_OF_DUSK, DARING_BUCCANEER, FANATICAL_FIREBRAND, FOREST, GRIZZLY_BEARS, ISLAND,
    KRARK_CLAN_STOKER, MASKWOOD_NEXUS, MISTWALKER, MOUNTAIN, SADISTIC_SKYMARCHER, SILVERGILL_ADEPT,
    SIMIAN_SPIRIT_GUIDE, SUMMON_THE_SCHOOL, SWAMP, THUNDERHERD_MIGRATION,
};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, Pick, Scenario};
use vellum_scenario_types::{Assertion, ME, Resolve};

const MAIN: Scenario = Scenario::setup().at(1, P0, TurnStep::PrecombatMain);

const NO_CAST: &[Action] = &[Action::assert(Assertion::CastAvailable {
    player: P0,
    zone: Zone::Hand,
    card: DARING_BUCCANEER,
    available: false,
})];

const PIRATES: &[Scenario] = &[
    MAIN.titled("Sacrificing Maskwood Nexus for red mana leaves no Pirate to reveal")
        .interaction(&[MASKWOOD_NEXUS, KRARK_CLAN_STOKER])
        .battlefield(P0, &[MASKWOOD_NEXUS, KRARK_CLAN_STOKER])
        .hand(P0, &[DARING_BUCCANEER, GRIZZLY_BEARS, MOUNTAIN])
        .actions(NO_CAST),
    MAIN.titled("Daring Buccaneer cannot reveal a card exiled for its red mana")
        .interaction(&[MASKWOOD_NEXUS, SIMIAN_SPIRIT_GUIDE])
        .battlefield(P0, &[MASKWOOD_NEXUS])
        .hand(P0, &[DARING_BUCCANEER, SIMIAN_SPIRIT_GUIDE, MOUNTAIN])
        .actions(NO_CAST),
    MAIN.titled("A Pirate on the battlefield cannot pay Daring Buccaneer's additional cost")
        .interaction(&[FANATICAL_FIREBRAND])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FANATICAL_FIREBRAND])
        .hand(P0, &[DARING_BUCCANEER, MOUNTAIN])
        .actions(NO_CAST),
    MAIN.titled("One Mountain and a Pirate in hand pay for Daring Buccaneer")
        .interaction(&[FANATICAL_FIREBRAND])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[DARING_BUCCANEER, FANATICAL_FIREBRAND])
        .actions(&[
            ME.casts(DARING_BUCCANEER),
            ME.tapped(MOUNTAIN, 1),
            Resolve,
            ME.controls(DARING_BUCCANEER, 1),
            ME.has(Zone::Hand, FANATICAL_FIREBRAND, 1),
        ]),
    MAIN.titled("Daring Buccaneer costs three mana when it is the only Pirate in hand")
        .battlefield(P0, &[MOUNTAIN; 3])
        .hand(P0, &[DARING_BUCCANEER])
        .actions(&[
            ME.casts(DARING_BUCCANEER),
            ME.tapped(MOUNTAIN, 3),
            Resolve,
            ME.controls(DARING_BUCCANEER, 1),
        ]),
];

const VAMPIRES: &[Scenario] = &[
    MAIN.titled("Sadistic Skymarcher reveals one of two Vampires and saves one mana")
        .interaction(&[CHAMPION_OF_DUSK, MISTWALKER])
        .battlefield(P0, &[SWAMP; 4])
        .hand(P0, &[SADISTIC_SKYMARCHER, CHAMPION_OF_DUSK, MISTWALKER])
        .actions(&[
            ME.casts(SADISTIC_SKYMARCHER),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.picks(CHAMPION_OF_DUSK),
            ME.tapped(SWAMP, 3),
            Resolve,
            ME.controls(SADISTIC_SKYMARCHER, 1),
            ME.has(Zone::Hand, CHAMPION_OF_DUSK, 1),
            ME.has(Zone::Hand, MISTWALKER, 1),
        ]),
    MAIN.titled("Sadistic Skymarcher can cost four mana even with a Vampire in hand")
        .interaction(&[CHAMPION_OF_DUSK])
        .battlefield(P0, &[SWAMP; 4])
        .hand(P0, &[SADISTIC_SKYMARCHER, CHAMPION_OF_DUSK])
        .actions(&[
            ME.casts(SADISTIC_SKYMARCHER),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.tapped(SWAMP, 4),
            Resolve,
            ME.controls(SADISTIC_SKYMARCHER, 1),
        ]),
];

const KINDRED: &[Scenario] = &[MAIN
    .titled("Silvergill Adept reveals a Merfolk sorcery and draws a card")
    .interaction(&[SUMMON_THE_SCHOOL])
    .battlefield(P0, &[ISLAND; 2])
    .hand(P0, &[SILVERGILL_ADEPT, SUMMON_THE_SCHOOL])
    .library(P0, &[FOREST])
    .actions(&[
        ME.casts(SILVERGILL_ADEPT),
        ME.tapped(ISLAND, 2),
        Resolve,
        ME.controls(SILVERGILL_ADEPT, 1),
        Resolve,
        ME.has(Zone::Hand, SUMMON_THE_SCHOOL, 1),
        ME.has(Zone::Hand, FOREST, 1),
    ])];

const CHANGELING: &[Scenario] = &[MAIN
    .titled("Thunderherd Migration reveals a changeling as a Dinosaur and finds a tapped Island")
    .interaction(&[MISTWALKER])
    .battlefield(P0, &[FOREST; 2])
    .hand(P0, &[THUNDERHERD_MIGRATION, MISTWALKER])
    .library(P0, &[ISLAND])
    .actions(&[
        ME.casts(THUNDERHERD_MIGRATION),
        ME.tapped(FOREST, 2),
        Resolve,
        ME.picks_up_to(ISLAND),
        ME.tapped(ISLAND, 1),
        ME.has(Zone::Hand, MISTWALKER, 1),
    ])];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DARING_BUCCANEER, PIRATES),
    (SADISTIC_SKYMARCHER, VAMPIRES),
    (SILVERGILL_ADEPT, KINDRED),
    (THUNDERHERD_MIGRATION, CHANGELING),
];
