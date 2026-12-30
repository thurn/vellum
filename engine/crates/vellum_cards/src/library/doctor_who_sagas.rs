//! Saga chapters of the Doctor Who Sagas that pay, permit or destroy as they resolve.

use vellum_card::Subtype;
use vellum_card_shared::props::Prop;
use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Action, Assertion, ME, Resolve, THEM, advance_to, wins};

use crate::names;

const JUDOON: &str = names::FUGITIVE_OF_THE_JUDOON;
const HEAVEN: &str = names::HEAVEN_SENT;
const FENRIC: &str = names::THE_CURSE_OF_FENRIC;
const DAY: &str = names::THE_DAY_OF_THE_DOCTOR;
const DOCTOR: &str = names::THE_SECOND_DOCTOR;
const ELEVENTH: &str = names::THE_ELEVENTH_HOUR;
const COPTER: &str = names::SMUGGLERS_COPTER;
const BASTION: &str = names::KARNS_BASTION;
const PILOT: &str = Prop::Vanilla;
const PRISONER: &str = "Prisoner Zero";
const ARBOR: &str = names::DRYAD_ARBOR;
const MYR: &str = names::DARKSTEEL_MYR;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const HUMAN: &str = Prop::FlashCreature;
const ARTIFACT: &str = Prop::Artifact;
const REMOVAL: &str = Prop::Removal;

const fn may_cast_from_exile(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Exile,
        card,
        available,
    })
}

/// "You may exile a Human you control and an artifact you control."
const PAIR: &[Scenario] = &[
    Scenario::new("Fugitive of the Judoon exiles the pair and finds a Doctor")
        .interaction(&[DOCTOR])
        .battlefield(P0, &[ARTIFACT])
        .permanents(
            P0,
            &[
                Permanent::new(JUDOON).counters(CounterKind::Lore, 2),
                Permanent::new(HUMAN).tapped(),
            ],
        )
        .library(P0, &[ISLAND, DOCTOR, ISLAND])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.picks_up_to(HUMAN),
            ME.picks_up_to(DOCTOR),
            ME.controls(DOCTOR, 1),
            ME.has(Zone::Exile, HUMAN, 1),
            ME.has(Zone::Exile, ARTIFACT, 1),
        ]),
    Scenario::new("Fugitive of the Judoon offers nothing without a Human")
        .interaction(&[DOCTOR])
        .battlefield(P0, &[ARTIFACT])
        .permanents(P0, &[Permanent::new(JUDOON).counters(CounterKind::Lore, 2)])
        .library(P0, &[ISLAND, DOCTOR, ISLAND])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.controls(ARTIFACT, 1),
            ME.controls(DOCTOR, 0),
            ME.has(Zone::Exile, ARTIFACT, 0),
        ]),
];

/// "Then if an opponent has 0 or less life, draw seven cards. Otherwise, exile this Saga and you
/// may cast it this turn."
const LAST_DAMAGE: &[Scenario] = &[
    Scenario::new("Heaven Sent exiles itself and is cast again the same turn")
        .battlefield(P0, &[ISLAND, MOUNTAIN])
        .permanents(P0, &[Permanent::new(HEAVEN).counters(CounterKind::Lore, 2)])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            THEM.life(19),
            ME.has(Zone::Exile, HEAVEN, 1),
            ME.casts(HEAVEN),
            Resolve,
            ME.controls(HEAVEN, 1),
        ]),
    Scenario::new("Heaven Sent's last point of damage draws seven cards")
        .life(P1, 1)
        .permanents(P0, &[Permanent::new(HEAVEN).counters(CounterKind::Lore, 2)])
        .library(P0, &[ISLAND; 9])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            wins(ME),
            ME.has_cards(Zone::Hand, 8),
        ]),
];

/// "For each creature destroyed this way, its controller creates a 3/3 green Mutant."
const DESTRUCTION: &[Scenario] =
    &[
        Scenario::new("The Curse of Fenric gives no Mutant for an indestructible creature")
            .interaction(&[MYR])
            .hand(P0, &[FENRIC])
            .battlefield(
                P0,
                &[ISLAND, ISLAND, names::FOREST, names::PLAINS, Prop::Vanilla],
            )
            .battlefield(P1, &[MYR])
            .actions(&[
                ME.casts(FENRIC),
                Resolve,
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.controls(MYR, 1),
                THEM.controls("Mutant Token", 0),
                ME.controls("Mutant Token", 1),
            ]),
    ];

/// "You may play that card for as long as this Saga remains on the battlefield."
const PERMISSION: &[Scenario] = &[
    Scenario::new("The Day of the Doctor lets the exiled legend be cast while it stays")
        .interaction(&[DOCTOR])
        .permanents(P0, &[Permanent::new(DAY).counters(CounterKind::Lore, 1)])
        .library(P0, &[ISLAND, ISLAND, DOCTOR, ISLAND])
        .library(P1, &[ISLAND; 3])
        .battlefield(P0, &[ISLAND, names::PLAINS, ISLAND, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.has(Zone::Exile, DOCTOR, 1),
            may_cast_from_exile(DOCTOR, true),
        ]),
    Scenario::new("The Day of the Doctor gone before it resolves permits nothing")
        .interaction(&[DOCTOR])
        .permanents(P0, &[Permanent::new(DAY).counters(CounterKind::Lore, 1)])
        .library(P0, &[ISLAND, ISLAND, DOCTOR, ISLAND])
        .library(P1, &[ISLAND; 3])
        .battlefield(P0, &[ISLAND, names::PLAINS, ISLAND, ISLAND])
        .hand(P1, &[REMOVAL])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            THEM.casts(REMOVAL),
            // The chapter ability then resolves by itself: nobody has anything left to do.
            Resolve,
            ME.has(Zone::Hand, DAY, 1),
            ME.has(Zone::Exile, DOCTOR, 1),
            may_cast_from_exile(DOCTOR, false),
        ]),
];

/// "Create a token that's a copy of target creature, except it's a legendary Alien named
/// Prisoner Zero." The token loses any non-Alien subtypes, such as Vehicle. Crewing is not
/// copied, so a Vehicle's token is no creature and can't have a creature type (CR 205.3d).
const PRISONER_ZERO: &[Scenario] = &[
    Scenario::new("Prisoner Zero copying a crewed Vehicle is no longer a Vehicle")
        .interaction(&[COPTER, BASTION])
        .battlefield(
            P0,
            &[COPTER, PILOT, BASTION, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .permanents(
            P0,
            &[Permanent::new(ELEVENTH).counters(CounterKind::Lore, 2)],
        )
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(COPTER, 2),
            Resolve,
            ME.activates(BASTION, 1),
            Resolve,
            ME.picks_up_to(ELEVENTH),
            ME.targets(COPTER),
            Resolve,
            ME.controls(PRISONER, 1),
            ME.has_subtype(PRISONER, Subtype::Vehicle, false),
            ME.has_subtype(PRISONER, Subtype::Alien, false),
        ]),
    Scenario::new("Prisoner Zero copying a land creature is only an Alien")
        .interaction(&[ARBOR, BASTION])
        .battlefield(P0, &[ARBOR, BASTION, ISLAND, ISLAND, ISLAND, ISLAND])
        .permanents(
            P0,
            &[Permanent::new(ELEVENTH).counters(CounterKind::Lore, 2)],
        )
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(BASTION, 1),
            Resolve,
            ME.picks_up_to(ELEVENTH),
            Resolve,
            ME.controls(PRISONER, 1),
            ME.has_subtype(PRISONER, Subtype::Alien, true),
            ME.has_subtype(PRISONER, Subtype::Dryad, false),
            ME.has_subtype(PRISONER, Subtype::Forest, false),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (JUDOON, PAIR),
    (HEAVEN, LAST_DAMAGE),
    (FENRIC, DESTRUCTION),
    (DAY, PERMISSION),
    (ELEVENTH, PRISONER_ZERO),
];
