//! An enchantment that becomes an Aura as its ability resolves and is attached to the card that
//! the same ability manifests, as Rageform and Lightform are: "When this enchantment enters, it
//! becomes an Aura with enchant creature. Manifest the top card of your library and attach this
//! enchantment to it."

use vellum_card::Subtype;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const RAGE: &str = names::RAGEFORM;
const LIGHT: &str = names::LIGHTFORM;
const BEARS: &str = props::GREEN_CREATURE.card;

const SETUP: Scenario = Scenario::setup()
    .hand(P0, &[RAGE])
    .battlefield(P0, &[names::MOUNTAIN; 4])
    .library(P0, &[BEARS, names::ISLAND, names::ISLAND])
    .library(P1, &[names::ISLAND; 3]);

/// The Aura is attached to nothing for a while as its own ability resolves, which no state-based
/// action sees (see [CR 704.4](https://yawgatog.com/resources/magic-rules/#R7044)). It goes to the
/// graveyard only where it was attached to nothing by the end. The effect that made it an Aura has
/// no duration, so it is one until it leaves the battlefield.
pub const SCENARIOS: &[Scenario] = &[
    SETUP
        .titled("Rageform enchants the card it manifested, and still does once that is face up")
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FOREST,
                names::FOREST,
            ],
        )
        .actions(&[
            ME.casts(RAGE),
            Resolve,
            ME.has_subtype(RAGE, Subtype::Aura, false),
            Resolve,
            ME.face_down(BEARS, 1),
            ME.controls(RAGE, 1),
            ME.creature(RAGE, false),
            ME.has_subtype(RAGE, Subtype::Aura, true),
            advance_to(3, TurnStep::PrecombatMain),
            Action::TurnFaceUp {
                player: P0,
                card: BEARS,
            },
            ME.face_down(BEARS, 0),
            ME.has_subtype(RAGE, Subtype::Aura, true),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(3, TurnStep::PostcombatMain),
            // Double strike deals the 2 damage twice.
            THEM.life(16),
        ]),
    SETUP
        .titled("Rageform stays an enchantment that is no Aura when its ability is countered")
        .interaction(&[names::STIFLE])
        .hand(P0, &[RAGE, names::STIFLE])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::ISLAND,
            ],
        )
        .actions(&[
            ME.casts(RAGE),
            Resolve,
            // Its only target is chosen for it.
            ME.casts(names::STIFLE),
            Resolve,
            stack(0),
            ME.controls(RAGE, 1),
            ME.has_subtype(RAGE, Subtype::Aura, false),
            ME.library_top(&[BEARS]),
        ]),
    SETUP
        .titled("Rageform's ability manifests a card though Rageform has left the battlefield")
        .interaction(&[names::DISENCHANT])
        .hand(P0, &[RAGE, names::DISENCHANT])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts(RAGE),
            Resolve,
            // Its only target is chosen for it.
            ME.casts(names::DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, RAGE, 1),
            Resolve,
            ME.face_down(BEARS, 1),
            ME.has(Zone::Graveyard, RAGE, 1),
        ]),
    SETUP
        .titled("Rageform goes to the graveyard when there is no card to manifest")
        .library(P0, &[])
        .actions(&[
            ME.casts(RAGE),
            Resolve,
            ME.controls(RAGE, 1),
            Resolve,
            ME.has(Zone::Graveyard, RAGE, 1),
        ]),
    // CR 701.40f: "that card isn't manifested".
    SETUP
        .titled("Rageform goes to the graveyard when a rule keeps the card in the library")
        .interaction(&[names::GRAFDIGGERS_CAGE])
        .battlefield(P1, &[names::GRAFDIGGERS_CAGE])
        .actions(&[
            ME.casts(RAGE),
            Resolve,
            Resolve,
            ME.library_top(&[BEARS]),
            ME.has(Zone::Graveyard, RAGE, 1),
        ]),
    // CR 702.16c: the manifested creature can't be enchanted by a red Aura.
    SETUP
        .titled("Rageform can't enchant a manifested creature that has protection from red")
        .interaction(&[names::ABSOLUTE_LAW])
        .battlefield(P1, &[names::ABSOLUTE_LAW])
        .actions(&[
            ME.casts(RAGE),
            Resolve,
            Resolve,
            ME.face_down(BEARS, 1),
            ME.has(Zone::Graveyard, RAGE, 1),
        ]),
    SETUP
        .titled("Rageform goes to the graveyard when the creature it enchants dies")
        .interaction(&[names::LIGHTNING_BOLT])
        .hand(P0, &[RAGE, names::LIGHTNING_BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .actions(&[
            ME.casts(RAGE),
            Resolve,
            Resolve,
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, RAGE, 1),
        ]),
    SETUP
        .titled("A second Rageform enchants the second card manifested and leaves the first alone")
        .interaction(&[names::LIGHTNING_BOLT])
        .hand(P0, &[RAGE, RAGE, names::LIGHTNING_BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 9])
        .library(P0, &[BEARS, props::VANILLA.card, names::ISLAND])
        .actions(&[
            ME.casts(RAGE),
            Resolve,
            Resolve,
            ME.casts(RAGE),
            Resolve,
            Resolve,
            ME.face_down(BEARS, 1),
            ME.face_down(props::VANILLA.card, 1),
            ME.controls(RAGE, 2),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.controls(RAGE, 1),
            ME.has(Zone::Graveyard, RAGE, 1),
            ME.face_down(props::VANILLA.card, 1),
        ]),
];

/// The manifested creature has what the Aura gives an enchanted creature.
pub const LIFELINK: &[Scenario] = &[SETUP
    .titled("Lightform's manifested creature has flying and lifelink")
    .hand(P0, &[LIGHT])
    .battlefield(P0, &[names::PLAINS; 3])
    .battlefield(P1, &[BEARS])
    .actions(&[
        ME.casts(LIGHT),
        Resolve,
        Resolve,
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.done_attacking(),
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEARS),
        advance_to(3, TurnStep::PostcombatMain),
        // The opponent's creature on the ground could not block it.
        THEM.life(18),
        ME.life(22),
    ])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(names::RAGEFORM, SCENARIOS), (names::LIGHTFORM, LIFELINK)];
