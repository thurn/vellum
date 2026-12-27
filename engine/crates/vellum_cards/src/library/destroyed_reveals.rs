//! "For each permanent destroyed this way, its controller reveals cards from the top of their
//! library until ..." ([`vellum_card::ChoiceEffect::RevealForDestroyed`]), and "each opponent
//! sacrifices an artifact creature and a nonartifact creature of their choice"
//! ([`vellum_card::ChoiceEffect::SacrificeByFilters`]): what was destroyed or sacrificed counts,
//! for each player apart, and every card enters or leaves at once (see
//! [CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)).

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use crate::{names, props};

const CREATIVITY: &str = names::INDOMITABLE_CREATIVITY;
const PREDICAMENT: &str = names::PERILOUS_PREDICAMENT;
/// An indestructible artifact creature.
const MYR: &str = names::DARKSTEEL_MYR;
const CUTTHROAT: &str = names::ZULAPORT_CUTTHROAT;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const SAMBAR: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const HOLE: &str = props::ARTIFACT.card;
const FLIER: &str = props::FLIER.card;
/// The first of the Cutthroat's two triggers.
const FIRST_DEATH: Pick = Pick::Trigger {
    card: CUTTHROAT,
    ability: 0,
};
/// The third player.
const OTHER: Player = Player(P2);

/// The spell, with mana for X of two.
const CREATING: Scenario = Scenario::setup()
    .hand(P0, &[CREATIVITY])
    .battlefield(P0, &[MOUNTAIN; 5]);

const CREATED: &[Scenario] = &[
    CREATING
        .titled("Each controller of a destroyed creature reveals from their own library")
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, SAMBAR],
        )
        .battlefield(P1, &[BEARS])
        .library(P0, &[ISLAND, HOLE, SWAMP])
        .library(P1, &[SWAMP, FLIER, ISLAND])
        .actions(&[
            ME.casts(CREATIVITY),
            ME.x(2),
            ME.targets(SAMBAR),
            Resolve,
            ME.controls(HOLE, 1),
            THEM.controls(FLIER, 1),
            ME.has_cards(Zone::Library, 2),
            THEM.has_cards(Zone::Library, 2),
        ]),
    CREATING
        .titled("A player who lost two permanents puts two different cards onto the battlefield")
        .battlefield(P1, &[BEARS, THOPTER])
        .library(P1, &[ISLAND, SAMBAR, SWAMP, HOLE, FLIER])
        .actions(&[
            ME.casts(CREATIVITY),
            ME.x(2),
            ME.targets(BEARS),
            Resolve,
            THEM.controls(SAMBAR, 1),
            THEM.controls(HOLE, 1),
            THEM.controls(FLIER, 0),
            THEM.has_cards(Zone::Library, 3),
        ]),
    CREATING
        .titled("A library with no artifact or creature card is revealed and shuffled")
        .battlefield(P1, &[BEARS])
        .library(P1, &[ISLAND, SWAMP])
        .actions(&[
            ME.casts(CREATIVITY),
            ME.x(1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Exile, ISLAND, 0),
            THEM.has_cards(Zone::Library, 2),
        ]),
    CREATING
        .titled("With X of zero nothing is destroyed and nothing is revealed")
        .battlefield(P1, &[BEARS])
        .library(P1, &[SAMBAR, SWAMP])
        .actions(&[
            ME.casts(CREATIVITY),
            ME.x(0),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.controls(SAMBAR, 0),
            THEM.has_cards(Zone::Library, 2),
        ]),
    CREATING
        .titled("An indestructible creature was not destroyed, so nothing replaces it")
        .interaction(&[MYR])
        .battlefield(P1, &[MYR, BEARS])
        .library(P1, &[SAMBAR, FLIER])
        .actions(&[
            ME.casts(CREATIVITY),
            ME.x(2),
            ME.targets(MYR),
            Resolve,
            THEM.controls(MYR, 1),
            THEM.controls(SAMBAR, 1),
            THEM.controls(FLIER, 0),
        ]),
    CREATING
        .titled("Two opponents each replace their own creature")
        .seats(3)
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[THOPTER])
        .library(P1, &[ISLAND, SAMBAR])
        .library(P2, &[SWAMP, FLIER])
        .actions(&[
            ME.casts(CREATIVITY),
            ME.x(2),
            ME.targets(BEARS),
            Resolve,
            THEM.controls(SAMBAR, 1),
            OTHER.controls(FLIER, 1),
        ]),
];

/// The spell and its mana.
const PERIL: Scenario = Scenario::setup()
    .hand(P0, &[PREDICAMENT])
    .battlefield(P0, &[SWAMP; 5]);

const SACRIFICED: &[Scenario] = &[
    PERIL
        .titled("The opponent chooses one creature of each kind, and the caster keeps theirs")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SAMBAR, THOPTER])
        .battlefield(P1, &[BEARS, SAMBAR, THOPTER, HOLE])
        .actions(&[
            ME.casts(PREDICAMENT),
            Resolve,
            THEM.picks(BEARS),
            THEM.controls(BEARS, 0),
            THEM.controls(THOPTER, 0),
            THEM.controls(SAMBAR, 1),
            THEM.controls(HOLE, 1),
            ME.controls(SAMBAR, 1),
            ME.controls(THOPTER, 1),
        ]),
    PERIL
        .titled("A missing kind of creature does not save the other")
        .battlefield(P1, &[BEARS, HOLE])
        .actions(&[
            ME.casts(PREDICAMENT),
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.controls(HOLE, 1),
        ]),
    PERIL
        .titled("An opponent with only an artifact creature sacrifices it")
        .battlefield(P1, &[THOPTER, HOLE])
        .actions(&[
            ME.casts(PREDICAMENT),
            Resolve,
            THEM.controls(THOPTER, 0),
            THEM.controls(HOLE, 1),
        ]),
    PERIL
        .titled("An opponent with no creature sacrifices nothing")
        .battlefield(P1, &[HOLE])
        .actions(&[ME.casts(PREDICAMENT), Resolve, THEM.controls(HOLE, 1)]),
    // Both leave in one event, so the Cutthroat sees the other die.
    PERIL
        .titled("The two are sacrificed at once")
        .interaction(&[CUTTHROAT])
        .battlefield(P1, &[CUTTHROAT, THOPTER])
        .actions(&[
            ME.casts(PREDICAMENT),
            Resolve,
            // One trigger for each, in the order their controller chooses.
            THEM.answers(DecisionKind::TriggerOrder, FIRST_DEATH),
            Resolve,
            Resolve,
            ME.life(18),
            THEM.life(22),
        ]),
    PERIL
        .titled("Each of two opponents sacrifices their own two creatures")
        .seats(3)
        .battlefield(P1, &[BEARS, THOPTER])
        .battlefield(P2, &[SAMBAR, THOPTER])
        .actions(&[
            ME.casts(PREDICAMENT),
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.controls(THOPTER, 0),
            OTHER.controls(SAMBAR, 0),
            OTHER.controls(THOPTER, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(CREATIVITY, CREATED), (PREDICAMENT, SACRIFICED)];
