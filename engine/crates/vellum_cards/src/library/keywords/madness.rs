//! Discarding to pay a cost and casting from exile with madness.

use vellum_card::{CounterKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const REASON: &str = names::ABANDON_REASON;
const THRILL: &str = names::THRILL_OF_POSSIBILITY;
const BEARS: &str = props::GREEN_CREATURE.card;
const MOUNTAIN: &str = names::MOUNTAIN;
const BIDDING: &str = names::GISAS_BIDDING;
const CONVERTER: &str = names::CURRENCY_CONVERTER;
const NETHERWORLD: &str = names::CALL_TO_THE_NETHERWORLD;
const KNIGHT: &str = names::BLACK_KNIGHT;

pub const DISCARD: &[Scenario] = &[
    Scenario::new("Abandon Reason must give its two bonuses to different creatures")
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, BEARS, props::VANILLA.card],
        )
        .hand(P0, &[REASON])
        .actions(&[
            ME.casts(REASON),
            ME.target_count(2),
            ME.targets(BEARS),
            // Only the other creature remains legal, so there is no second prompt.
            Resolve,
            ME.pt(BEARS, 3, 2),
            ME.pt(props::VANILLA.card, 3, 1),
        ]),
    Scenario::new("Declining madness leaves Abandon Reason in the graveyard")
        .interaction(&[THRILL])
        .hand(P0, &[THRILL, REASON])
        .battlefield(P0, &[MOUNTAIN; 5])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.casts(THRILL),
            ME.no(),
            Resolve,
            ME.has(Zone::Graveyard, REASON, 1),
            ME.has_cards(Zone::Hand, 2),
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Graveyard,
                card: REASON,
                available: false,
            }),
        ]),
    Scenario::new("Madness resolves before the draw spell its discard paid for")
        .interaction(&[THRILL])
        .hand(P0, &[THRILL, REASON])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, BEARS])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.casts(THRILL),
            ME.yes(),
            ME.target_count(1),
            stack(2),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            Resolve,
            ME.pt(BEARS, 3, 2),
            ME.has(Zone::Graveyard, REASON, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Chalice on three counters Abandon Reason cast for two mana")
        .interaction(&[THRILL, names::CHALICE_OF_THE_VOID])
        .hand(P0, &[THRILL, REASON])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, BEARS])
        .permanents(
            P1,
            &[Permanent::new(names::CHALICE_OF_THE_VOID).counters(CounterKind::Charge, 3)],
        )
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.casts(THRILL),
            ME.yes(),
            ME.target_count(1),
            Resolve,
            Resolve,
            ME.tapped(MOUNTAIN, 4),
            ME.pt(BEARS, 2, 2),
            ME.has(Zone::Graveyard, REASON, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Thalia taxes the madness cost of Abandon Reason")
        .interaction(&[THRILL, names::THALIA_GUARDIAN_OF_THRABEN])
        .hand(P0, &[THRILL, REASON])
        .battlefield(P0, &[MOUNTAIN; 6])
        .battlefield(P1, &[names::THALIA_GUARDIAN_OF_THRABEN])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.casts(THRILL),
            ME.yes(),
            ME.target_count(1),
            Resolve,
            Resolve,
            ME.tapped(MOUNTAIN, 6),
            THEM.pt(names::THALIA_GUARDIAN_OF_THRABEN, 3, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Megrim deals damage even when the discarded Abandon Reason is cast from exile")
        .interaction(&[THRILL, names::MEGRIM])
        .hand(P0, &[THRILL, REASON])
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield(P1, &[names::MEGRIM, BEARS])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            // The active player's Megrim trigger goes on the stack before madness.
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.casts(THRILL),
            ME.yes(),
            ME.target_count(1),
            Resolve,
            Resolve,
            Resolve,
            THEM.pt(BEARS, 3, 2),
            ME.life(18),
            ME.has(Zone::Graveyard, REASON, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Discarding Abandon Reason to hand size permits casting it in cleanup")
        .at(1, P0, TurnStep::PostcombatMain)
        .hand(
            P0,
            &[
                REASON, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, BEARS])
        .actions(&[
            advance_to(1, TurnStep::End),
            ME.passes(),
            ME.picks(REASON),
            ME.yes(),
            ME.target_count(1),
            Resolve,
            ME.pt(BEARS, 3, 2),
            ME.has(Zone::Graveyard, REASON, 1),
            ME.has_cards(Zone::Hand, 7),
            ME.tapped(MOUNTAIN, 2),
        ]),
    Scenario::new("Milling Abandon Reason triggers neither madness nor Currency Converter")
        .interaction(&[names::MENTAL_NOTE, CONVERTER])
        .hand(P0, &[names::MENTAL_NOTE])
        .battlefield(P0, &[names::ISLAND, MOUNTAIN, MOUNTAIN, CONVERTER])
        .library(P0, &[REASON, names::FOREST, names::SWAMP])
        .actions(&[
            ME.casts(names::MENTAL_NOTE),
            Resolve,
            ME.has(Zone::Graveyard, REASON, 1),
            ME.has(Zone::Hand, names::SWAMP, 1),
            stack(0),
        ]),
];

const THIRST: &str = names::THIRST_FOR_DISCOVERY;

pub const TIMING: &[Scenario] =
    &[
        Scenario::new("Madness casts Gisa's Bidding during the opponent's upkeep")
            .interaction(&[THIRST])
            .hand(P0, &[THIRST, BIDDING])
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .library(
                P0,
                &[
                    props::ARTIFACT.card,
                    props::ARTIFACT.card,
                    props::ARTIFACT.card,
                    names::ISLAND,
                ],
            )
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                THEM.passes(),
                ME.casts(THIRST),
                Resolve,
                ME.picks(BIDDING),
                ME.yes(),
                Resolve,
                ME.controls("Zombie Token", 2),
                ME.has(Zone::Graveyard, BIDDING, 1),
            ]),
    ];

pub const NETHERWORLD_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Call to the Netherworld is cast for its madness cost when discarded")
            .interaction(&[THRILL, KNIGHT])
            .hand(P0, &[THRILL, NETHERWORLD])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
            .graveyard(P0, &[KNIGHT])
            .library(P0, &[names::FOREST, names::ISLAND])
            .actions(&[
                ME.casts(THRILL),
                ME.yes(),
                // The Knight is the only target, so there is no prompt for it.
                Resolve,
                ME.has(Zone::Hand, KNIGHT, 1),
                ME.has(Zone::Graveyard, NETHERWORLD, 1),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (REASON, DISCARD),
    (BIDDING, TIMING),
    (NETHERWORLD, NETHERWORLD_SCENARIOS),
];
