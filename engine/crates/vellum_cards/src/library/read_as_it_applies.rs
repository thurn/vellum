//! What an effect reads as it applies: the types a spell had on the stack, the lands already
//! played this turn, the current power of a creature, and who controls an Aura or its permanent.

use vellum_card::{DecisionKind, FaceIx, Zone};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names::{
    ARCANE_LABORATORY, BRAMBLE_ELEMENTAL, BRINDLE_SHOAT, CHEMISTERS_TRICK, CLOUDSHIFT, CONFISCATE,
    ENSLAVE, FLICKER, FOREST, FUGITIVE_WIZARD, GRAVE_UPHEAVAL, HYPERGENESIS, IMPERIAL_OUTRIDER,
    ISLAND, LEONIN_ARBITER, LUMITHREAD_FIELD, MARK_OF_THE_ONI, MINA_AND_DENN_WILDBORN, MOUNTAIN,
    PLAINS, POSSIBILITY_STORM, SWAMP, THE_GITROG_MONSTER, WILD_BEASTMASTER,
};
use crate::props;

/// A free creature with no abilities to choose for.
const THOPTER: &str = props::COLORLESS_CREATURE.card;

// A negative X counts as zero when it changes power and toughness (CR 107.1b).
const NEGATIVE_POWER: &[Scenario] =
    &[
        Scenario::new("Wild Beastmaster at -1 power leaves the other attacker unchanged")
            .interaction(&[IMPERIAL_OUTRIDER, CHEMISTERS_TRICK])
            .battlefield(P0, &[WILD_BEASTMASTER, IMPERIAL_OUTRIDER])
            .battlefield(P1, &[ISLAND, MOUNTAIN])
            .hand(P1, &[CHEMISTERS_TRICK])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(WILD_BEASTMASTER),
                ME.attacks_with(IMPERIAL_OUTRIDER),
                THEM.casts(CHEMISTERS_TRICK),
                THEM.targets(WILD_BEASTMASTER),
                Resolve,
                ME.pt(WILD_BEASTMASTER, -1, 1),
                // Nobody could respond to the trigger, so it has resolved too.
                stack(0),
                ME.pt(IMPERIAL_OUTRIDER, 1, 5),
            ]),
    ];

// Enslave's effect depends on Confiscate's, which changes who "you" is, so the older Aura
// applies second (CR 613.8a).
const STOLEN_AURA: &[Scenario] =
    &[
        Scenario::new("Confiscating Enslave gives its new controller the enslaved creature too")
            .interaction(&[FUGITIVE_WIZARD, CONFISCATE])
            .battlefield(P0, &[SWAMP; 6])
            .hand(P0, &[ENSLAVE])
            .battlefield(
                P1,
                &[
                    FUGITIVE_WIZARD,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                ],
            )
            .hand(P1, &[CONFISCATE])
            .library(P0, &[SWAMP; 3])
            .library(P1, &[ISLAND; 3])
            .actions(&[
                ME.casts(ENSLAVE),
                Resolve,
                ME.controls(FUGITIVE_WIZARD, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(CONFISCATE),
                THEM.targets(ENSLAVE),
                Resolve,
                THEM.controls(ENSLAVE, 1),
                THEM.controls(FUGITIVE_WIZARD, 1),
                ME.controls(FUGITIVE_WIZARD, 0),
            ]),
    ];

// A spell cast for its morph cost is a creature spell, though the exiled card is only an
// enchantment (CR 702.37a and CR 608.2h).
const FACE_DOWN_SPELL: &[Scenario] =
    &[
        Scenario::new("Possibility Storm looks for a creature after a face-down Lumithread Field")
            .interaction(&[LUMITHREAD_FIELD, ARCANE_LABORATORY])
            .battlefield(P0, &[POSSIBILITY_STORM, PLAINS, PLAINS, PLAINS])
            .hand(P0, &[LUMITHREAD_FIELD])
            .library(P0, &[ARCANE_LABORATORY, THOPTER, ISLAND])
            .actions(&[
                ME.casts_face(LUMITHREAD_FIELD, FaceIx::DOWN),
                stack(2),
                Resolve,
                ME.has(Zone::Exile, LUMITHREAD_FIELD, 1),
                ME.has(Zone::Exile, ARCANE_LABORATORY, 1),
                ME.chooses(DecisionKind::CastOffer, THOPTER),
                ME.library_top(&[ISLAND]),
                ME.has_cards(Zone::Exile, 0),
                Resolve,
                ME.controls(THOPTER, 1),
            ]),
    ];

// Paying {2} takes priority, which nobody has while the ability resolves (CR 116.2d).
const NO_SEARCH: &[Scenario] =
    &[
        Scenario::new("Landcycling finds nothing if Leonin Arbiter was not paid in time")
            .interaction(&[LEONIN_ARBITER])
            .battlefield(P0, &[SWAMP; 4])
            .battlefield(P1, &[LEONIN_ARBITER])
            .hand(P0, &[GRAVE_UPHEAVAL])
            .library(P0, &[MOUNTAIN, FOREST])
            .actions(&[
                ME.activates(GRAVE_UPHEAVAL, 1),
                ME.has(Zone::Graveyard, GRAVE_UPHEAVAL, 1),
                stack(1),
                Resolve,
                stack(0),
                ME.tapped(SWAMP, 2),
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Library, 2),
            ]),
    ];

// Suspending a card needs a time when its owner could begin to cast it (CR 702.62a).
const SPELL_CAP: &[Scenario] =
    &[
        Scenario::new("Arcane Laboratory stops a suspend after the turn's one spell")
            .interaction(&[ARCANE_LABORATORY, BRINDLE_SHOAT])
            .battlefield(
                P0,
                &[ARCANE_LABORATORY, FOREST, FOREST, FOREST, FOREST, FOREST],
            )
            .hand(P0, &[BRINDLE_SHOAT, HYPERGENESIS, ISLAND])
            .actions(&[
                // Passing, playing the land, casting the Shoat and suspending Hypergenesis.
                ME.deciding(DecisionKind::Priority, 4),
                ME.casts(BRINDLE_SHOAT),
                Resolve,
                ME.controls(BRINDLE_SHOAT, 1),
                ME.tapped(FOREST, 2),
                // Three Forests are left for the suspend cost, but only passing and the land remain.
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];

// The number of lands already played this turn is compared with the current allowance, which
// a new object raises only as much as the old one did (CR 305.2a).
const LAND_COUNT: &[Scenario] =
    &[
        Scenario::new("Flickering The Gitrog Monster gives no third land play")
            .interaction(&[FLICKER])
            .battlefield(P0, &[THE_GITROG_MONSTER, PLAINS, PLAINS])
            .hand(P0, &[FLICKER, ISLAND, MOUNTAIN, FOREST, THOPTER])
            .actions(&[
                ME.plays(ISLAND),
                // Passing, either land, Flicker and the free Thopter.
                ME.deciding(DecisionKind::Priority, 5),
                ME.plays(MOUNTAIN),
                ME.deciding(DecisionKind::Priority, 3),
                ME.casts(FLICKER),
                ME.targets(THE_GITROG_MONSTER),
                Resolve,
                ME.controls(THE_GITROG_MONSTER, 1),
                // Passing and the Thopter: a third land would be another candidate.
                ME.has(Zone::Hand, FOREST, 1),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];

const LAND_COUNT_AGAIN: &[Scenario] =
    &[
        Scenario::new("Cloudshift on Mina and Denn gives no third land play")
            .interaction(&[CLOUDSHIFT])
            .battlefield(P0, &[MINA_AND_DENN_WILDBORN, PLAINS])
            .hand(P0, &[CLOUDSHIFT, ISLAND, MOUNTAIN, FOREST, THOPTER])
            .actions(&[
                ME.plays(ISLAND),
                ME.plays(MOUNTAIN),
                ME.casts(CLOUDSHIFT),
                Resolve,
                ME.controls(MINA_AND_DENN_WILDBORN, 1),
                ME.has(Zone::Hand, FOREST, 1),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];

// The Aura's controller already controls the creature when the trigger event is checked
// (CR 603.10 and CR 604.1).
const TAKEN_ON_ARRIVAL: &[Scenario] =
    &[
        Scenario::new("Mark of the Oni takes Bramble Elemental before its Saprolings are made")
            .interaction(&[MARK_OF_THE_ONI])
            .battlefield(P0, &[SWAMP; 3])
            .hand(P0, &[MARK_OF_THE_ONI])
            .battlefield(P1, &[BRAMBLE_ELEMENTAL])
            .actions(&[
                ME.casts(MARK_OF_THE_ONI),
                Resolve,
                ME.controls(BRAMBLE_ELEMENTAL, 1),
                stack(1),
                Resolve,
                ME.controls("Saproling Token", 2),
                THEM.controls("Saproling Token", 0),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (WILD_BEASTMASTER, NEGATIVE_POWER),
    (ENSLAVE, STOLEN_AURA),
    (POSSIBILITY_STORM, FACE_DOWN_SPELL),
    (GRAVE_UPHEAVAL, NO_SEARCH),
    (HYPERGENESIS, SPELL_CAP),
    (THE_GITROG_MONSTER, LAND_COUNT),
    (MINA_AND_DENN_WILDBORN, LAND_COUNT_AGAIN),
    (BRAMBLE_ELEMENTAL, TAKEN_ON_ARRIVAL),
];
