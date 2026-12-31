//! Copy effects meeting other cards: what a copy takes of the object it copies ([CR 707.2]), and
//! what a copy of a spell keeps of the choices made for it ([CR 707.10]).
//!
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{Assertion, ME, Resolve, THEM, advance_to};

use crate::names::{
    ABSORBING_MAN, AETHER_FIGMENT, ALLOY_MYR, ALPHA_MYR, ASCETICISM, BLUSTERSQUALL,
    CLEVER_IMPERSONATOR, CLONE, COMPOSITE_GOLEM, COPY_ENCHANTMENT, CRUCIBLE_OF_FIRE,
    CURSE_OF_ECHOES, DEADBRIDGE_CHANT, DOUBLE_MAJOR, ECHOING_DEEPS, ELDRAZI_MIMIC, ELVISH_MYSTIC,
    ENDLESS_ONE, EVERMIND, EXPEDITION_MAP, FAERIE_ARTISANS, FALKENRATH_NOBLE, FOREST,
    FURNACE_WHELP, GEIST_OF_THE_MOORS, GLIMMERPOST, HARMONIC_SLIVER, HIVE_MIND, HOWLING_BANSHEE,
    HUMBLE_DEFECTOR, HUNTMASTER_OF_THE_FELLS, IMPOSTOR_SYNDROME, INFERNO_FIST, INFINITE_REFLECTION,
    INTO_THE_FRAY, ISLAND, ISOCHRON_SCEPTER, KIKI_JIKI_MIRROR_BREAKER, KINDRED_DISCOVERY, KITESAIL,
    LIGHTNING_BOLT, MEMNITE, MIMIC_VAT, MOUNTAIN, ORNITHOPTER, PALEONTOLOGISTS_PICK_AXE,
    PHANTASMAL_IMAGE, PHYREXIAN_VAULT, PILLARFIELD_OX, PLAINS, PROGENITOR_MIMIC,
    RAVAGER_OF_THE_FELLS, REANIMATE, SHRIVEL, SOL_RING, SWAMP, THIEVING_SKYDIVER,
    THRASHING_BRONTODON, TITANIC_GROWTH, ULTRON_ARTIFICIAL_MALEVOLENCE, ULTRON_DRONE, URZAS_SAGA,
    VESUVA, VOICE_OF_RESURGENCE, ZADA_HEDRON_GRINDER,
};
use crate::props;

const BEARS: &str = props::GREEN_CREATURE.card;

/// A kicked cast of `card` by player 0.
const fn kicks(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// Each scenario by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (
        ABSORBING_MAN,
        &[
            Scenario::new("A creature that copies an enchantment has its ability as a creature")
                .interaction(&[IMPOSTOR_SYNDROME])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[ABSORBING_MAN, IMPOSTOR_SYNDROME])
                .actions(&[
                    ME.target_count(1),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(ABSORBING_MAN),
                    ME.chooses(DecisionKind::TriggerOrder, ABSORBING_MAN),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(16),
                    ME.controls(ABSORBING_MAN, 3),
                ]),
        ],
    ),
    (
        CLEVER_IMPERSONATOR,
        &[
            Scenario::new("A copy of an enchantment makes its own choice as it enters")
                .interaction(&[KINDRED_DISCOVERY, MEMNITE])
                .at(2, P1, TurnStep::PrecombatMain)
                .battlefield(P0, &[KINDRED_DISCOVERY])
                .battlefield(P1, &[ISLAND; 4])
                .hand(
                    P1,
                    &[CLEVER_IMPERSONATOR, ORNITHOPTER, ORNITHOPTER, MEMNITE],
                )
                .library(P1, &[ISLAND; 4])
                .actions(&[
                    THEM.casts(CLEVER_IMPERSONATOR),
                    Resolve,
                    THEM.picks_up_to(KINDRED_DISCOVERY),
                    THEM.answers(DecisionKind::ChooseObject, Pick::Named { name: "Thopter" }),
                    THEM.casts(ORNITHOPTER),
                    Resolve,
                    Resolve,
                    THEM.casts(ORNITHOPTER),
                    Resolve,
                    Resolve,
                    THEM.casts(MEMNITE),
                    Resolve,
                    THEM.has_cards(Zone::Hand, 2),
                ]),
        ],
    ),
    (
        FAERIE_ARTISANS,
        &[
            Scenario::new("A creature keeps its sacrifice ability beside its token copy")
                .interaction(&[THRASHING_BRONTODON, ALPHA_MYR])
                .at(2, P1, TurnStep::PrecombatMain)
                .battlefield(P0, &[FAERIE_ARTISANS, ALPHA_MYR])
                .battlefield(P1, &[FOREST; 4])
                .hand(P1, &[THRASHING_BRONTODON])
                .actions(&[
                    THEM.casts(THRASHING_BRONTODON),
                    Resolve,
                    Resolve,
                    ME.controls(THRASHING_BRONTODON, 1),
                    THEM.activates(THRASHING_BRONTODON, 0),
                    THEM.targets(ALPHA_MYR),
                    Resolve,
                    ME.has(Zone::Graveyard, ALPHA_MYR, 1),
                    THEM.has(Zone::Graveyard, THRASHING_BRONTODON, 1),
                    ME.controls(THRASHING_BRONTODON, 1),
                ]),
        ],
    ),
    (
        COPY_ENCHANTMENT,
        &[
            Scenario::new(
                "A copy of an opponent's Crucible of Fire raises its controller's Dragon",
            )
            .interaction(&[CRUCIBLE_OF_FIRE, FURNACE_WHELP])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, FURNACE_WHELP])
            .hand(P0, &[COPY_ENCHANTMENT])
            .battlefield(P1, &[CRUCIBLE_OF_FIRE])
            .actions(&[
                ME.casts(COPY_ENCHANTMENT),
                Resolve,
                ME.picks_up_to(CRUCIBLE_OF_FIRE),
                ME.pt(FURNACE_WHELP, 5, 5),
            ]),
        ],
    ),
    (
        COPY_ENCHANTMENT,
        &[
            Scenario::new("A copy of an Aura attaches to a creature its controller chooses")
                .interaction(&[INFERNO_FIST])
                .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, GEIST_OF_THE_MOORS])
                .hand(P0, &[INFERNO_FIST])
                .battlefield(P1, &[ISLAND, ISLAND, ISLAND, BEARS, BEARS])
                .hand(P1, &[COPY_ENCHANTMENT])
                .library(P1, &[ISLAND; 2])
                .actions(&[
                    ME.casts(INFERNO_FIST),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(COPY_ENCHANTMENT),
                    Resolve,
                    THEM.picks_up_to(INFERNO_FIST),
                    THEM.chooses(DecisionKind::ChooseObject, BEARS),
                    ME.pt(GEIST_OF_THE_MOORS, 5, 1),
                    THEM.controls(INFERNO_FIST, 1),
                ]),
        ],
    ),
    (
        ECHOING_DEEPS,
        &[
            Scenario::new("A land that copies a Saga card in a graveyard starts its chapters")
                .interaction(&[URZAS_SAGA])
                .hand(P0, &[ECHOING_DEEPS])
                .graveyard(P0, &[URZAS_SAGA])
                .actions(&[
                    ME.plays(ECHOING_DEEPS),
                    ME.picks_up_to(URZAS_SAGA),
                    ME.tapped(URZAS_SAGA, 1),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: URZAS_SAGA,
                        kind: CounterKind::Lore,
                        count: 1,
                    }),
                ]),
        ],
    ),
    (
        CLONE,
        &[Scenario::new("A copy of a kicked creature was not kicked")
            .interaction(&[AETHER_FIGMENT, SHRIVEL])
            .battlefield(
                P0,
                &[
                    ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, SWAMP,
                    SWAMP,
                ],
            )
            .hand(P0, &[AETHER_FIGMENT, CLONE, SHRIVEL])
            .actions(&[
                kicks(AETHER_FIGMENT),
                Resolve,
                ME.casts(CLONE),
                Resolve,
                ME.picks_up_to(AETHER_FIGMENT),
                ME.casts(SHRIVEL),
                Resolve,
                ME.controls(AETHER_FIGMENT, 1),
                ME.has(Zone::Graveyard, CLONE, 1),
            ])],
    ),
    (
        CLONE,
        &[Scenario::new(
            "A copy of a permanent spell keeps its X, and a copy of the permanent has none",
        )
        .interaction(&[ENDLESS_ONE, DOUBLE_MAJOR])
        .battlefield(
            P0,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST],
        )
        .hand(P0, &[ENDLESS_ONE, CLONE, DOUBLE_MAJOR])
        .actions(&[
            ME.casts(ENDLESS_ONE),
            ME.x(1),
            ME.casts(DOUBLE_MAJOR),
            Resolve,
            Resolve,
            Resolve,
            ME.controls(ENDLESS_ONE, 2),
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(ENDLESS_ONE),
            ME.controls(ENDLESS_ONE, 2),
            ME.has(Zone::Graveyard, CLONE, 1),
        ])],
    ),
    (
        PALEONTOLOGISTS_PICK_AXE,
        &[
            Scenario::new("Equipping the front face of the Pick-Axe copies nothing")
                .interaction(&[FALKENRATH_NOBLE, ELVISH_MYSTIC])
                .battlefield(
                    P0,
                    &[
                        FOREST,
                        FOREST,
                        FOREST,
                        FALKENRATH_NOBLE,
                        ELVISH_MYSTIC,
                        PALEONTOLOGISTS_PICK_AXE,
                    ],
                )
                .actions(&[
                    ME.activates(PALEONTOLOGISTS_PICK_AXE, 1),
                    ME.targets(ELVISH_MYSTIC),
                    Resolve,
                    ME.controls(ELVISH_MYSTIC, 1),
                    ME.controls(FALKENRATH_NOBLE, 1),
                ]),
        ],
    ),
    (
        ELDRAZI_MIMIC,
        &[
            Scenario::new("Eldrazi Mimic takes the power and toughness of a colorless creature")
                .interaction(&[COMPOSITE_GOLEM])
                .battlefield(
                    P0,
                    &[
                        PLAINS,
                        PLAINS,
                        PLAINS,
                        PLAINS,
                        PLAINS,
                        PLAINS,
                        ELDRAZI_MIMIC,
                    ],
                )
                .hand(P0, &[COMPOSITE_GOLEM])
                .actions(&[
                    ME.casts(COMPOSITE_GOLEM),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.pt(ELDRAZI_MIMIC, 4, 4),
                ]),
        ],
    ),
    (
        INFINITE_REFLECTION,
        &[
            Scenario::new("A reanimated creature enters as a copy of the enchanted creature")
                .interaction(&[REANIMATE])
                .battlefield(
                    P0,
                    &[
                        ISLAND, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
                        BEARS,
                    ],
                )
                .hand(P0, &[REANIMATE, INFINITE_REFLECTION])
                .graveyard(P0, &[PILLARFIELD_OX])
                .actions(&[
                    ME.casts(INFINITE_REFLECTION),
                    Resolve,
                    Resolve,
                    ME.casts(REANIMATE),
                    Resolve,
                    ME.controls(BEARS, 2),
                ]),
        ],
    ),
    (
        ISOCHRON_SCEPTER,
        &[
            Scenario::new("Isochron Scepter exiles an instant as it enters")
                .interaction(&[LIGHTNING_BOLT])
                .battlefield(P0, &[FOREST; 4])
                .hand(P0, &[ISOCHRON_SCEPTER, LIGHTNING_BOLT])
                .actions(&[
                    ME.casts(ISOCHRON_SCEPTER),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Exile, LIGHTNING_BOLT, 1),
                    THEM.life(20),
                ]),
        ],
    ),
    (
        KIKI_JIKI_MIRROR_BREAKER,
        &[
            Scenario::new("A token copy of Voice of Resurgence is another Voice")
                .interaction(&[VOICE_OF_RESURGENCE])
                .battlefield(P0, &[KIKI_JIKI_MIRROR_BREAKER, VOICE_OF_RESURGENCE])
                .actions(&[
                    ME.activates(KIKI_JIKI_MIRROR_BREAKER, 0),
                    Resolve,
                    ME.controls(VOICE_OF_RESURGENCE, 2),
                ]),
        ],
    ),
    (
        KIKI_JIKI_MIRROR_BREAKER,
        &[
            Scenario::new("A token another player controls by the end step is not sacrificed")
                .interaction(&[HUMBLE_DEFECTOR, BLUSTERSQUALL])
                .at(2, P1, TurnStep::Upkeep)
                .battlefield(P0, &[ISLAND])
                .hand(P0, &[BLUSTERSQUALL])
                .battlefield(P1, &[KIKI_JIKI_MIRROR_BREAKER, HUMBLE_DEFECTOR])
                .library(P1, &[ISLAND; 4])
                .actions(&[
                    THEM.passes(),
                    ME.casts(BLUSTERSQUALL),
                    ME.targets(HUMBLE_DEFECTOR),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.activates(KIKI_JIKI_MIRROR_BREAKER, 0),
                    Resolve,
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    THEM.done_attacking(),
                    advance_to(2, TurnStep::PostcombatMain),
                    THEM.activates(HUMBLE_DEFECTOR, 0),
                    Resolve,
                    advance_to(3, TurnStep::Upkeep),
                    ME.controls(HUMBLE_DEFECTOR, 1),
                    THEM.controls(HUMBLE_DEFECTOR, 1),
                ]),
        ],
    ),
    (
        MIMIC_VAT,
        &[
            Scenario::new("A Clone that dies as a copy is exiled with Mimic Vat as a Clone")
                .interaction(&[CLONE, PHYREXIAN_VAULT])
                .battlefield(
                    P0,
                    &[
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        MIMIC_VAT,
                        PHYREXIAN_VAULT,
                    ],
                )
                .hand(P0, &[CLONE])
                .library(P0, &[ISLAND; 4])
                .battlefield(P1, &[BEARS])
                .library(P1, &[ISLAND; 4])
                .actions(&[
                    ME.casts(CLONE),
                    Resolve,
                    ME.picks_up_to(BEARS),
                    ME.activates(PHYREXIAN_VAULT, 0),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Exile, CLONE, 1),
                ]),
        ],
    ),
    (
        PHANTASMAL_IMAGE,
        &[
            Scenario::new("A copy of Howling Banshee makes each player lose life again")
                .interaction(&[HOWLING_BANSHEE])
                .battlefield(P0, &[ISLAND, ISLAND])
                .hand(P0, &[PHANTASMAL_IMAGE])
                .battlefield(P1, &[HOWLING_BANSHEE])
                .actions(&[
                    ME.casts(PHANTASMAL_IMAGE),
                    Resolve,
                    ME.picks_up_to(HOWLING_BANSHEE),
                    Resolve,
                    ME.controls(HOWLING_BANSHEE, 1),
                    ME.life(17),
                    THEM.life(17),
                ]),
        ],
    ),
    (
        PHANTASMAL_IMAGE,
        &[
            Scenario::new("A copy of a transformed creature is its back face and dies to a spell")
                .interaction(&[HUNTMASTER_OF_THE_FELLS, ASCETICISM, TITANIC_GROWTH])
                .battlefield(P0, &[HUNTMASTER_OF_THE_FELLS, ASCETICISM])
                .battlefield(P1, &[ISLAND, ISLAND, FOREST, FOREST])
                .hand(P1, &[PHANTASMAL_IMAGE, TITANIC_GROWTH])
                .library(P0, &[ISLAND; 3])
                .library(P1, &[ISLAND; 3])
                .actions(&[
                    ME.done_attacking(),
                    advance_to(2, TurnStep::Upkeep),
                    Resolve,
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(PHANTASMAL_IMAGE),
                    Resolve,
                    THEM.picks_up_to(RAVAGER_OF_THE_FELLS),
                    THEM.pt(RAVAGER_OF_THE_FELLS, 4, 4),
                    THEM.casts(TITANIC_GROWTH),
                    Resolve,
                    Resolve,
                    THEM.controls(RAVAGER_OF_THE_FELLS, 0),
                    THEM.has(Zone::Graveyard, PHANTASMAL_IMAGE, 1),
                    THEM.has(Zone::Graveyard, TITANIC_GROWTH, 1),
                ]),
        ],
    ),
    (
        HARMONIC_SLIVER,
        &[
            Scenario::new("Each Sliver gives a new Sliver another instance of its ability")
                .interaction(&[ALLOY_MYR, KITESAIL])
                .battlefield(P0, &[FOREST, PLAINS, PLAINS])
                .hand(P0, &[HARMONIC_SLIVER])
                .battlefield(P1, &[ALLOY_MYR, KITESAIL, HARMONIC_SLIVER])
                .actions(&[
                    ME.casts(HARMONIC_SLIVER),
                    Resolve,
                    ME.targets(ALLOY_MYR),
                    ME.targets(KITESAIL),
                    Resolve,
                    Resolve,
                    THEM.has(Zone::Graveyard, ALLOY_MYR, 1),
                    THEM.has(Zone::Graveyard, KITESAIL, 1),
                ]),
        ],
    ),
    (
        DEADBRIDGE_CHANT,
        &[
            Scenario::new("Deadbridge Chant returns Progenitor Mimic, which copies as it enters")
                .interaction(&[PROGENITOR_MIMIC])
                .battlefield(P0, &[SWAMP, SWAMP, SWAMP, FOREST, FOREST, FOREST, BEARS])
                .hand(P0, &[DEADBRIDGE_CHANT])
                .library(
                    P0,
                    &[
                        PROGENITOR_MIMIC,
                        PROGENITOR_MIMIC,
                        PROGENITOR_MIMIC,
                        PROGENITOR_MIMIC,
                        PROGENITOR_MIMIC,
                        PROGENITOR_MIMIC,
                        PROGENITOR_MIMIC,
                        PROGENITOR_MIMIC,
                        PROGENITOR_MIMIC,
                        PROGENITOR_MIMIC,
                        ISLAND,
                        ISLAND,
                    ],
                )
                .library(P1, &[ISLAND; 3])
                .actions(&[
                    ME.casts(DEADBRIDGE_CHANT),
                    Resolve,
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.picks_up_to(BEARS),
                    ME.controls(BEARS, 2),
                    ME.has(Zone::Graveyard, PROGENITOR_MIMIC, 9),
                ]),
        ],
    ),
    (
        ULTRON_ARTIFICIAL_MALEVOLENCE,
        &[
            Scenario::new("Ultron makes a token copy of an artifact creature that enters")
                .interaction(&[ULTRON_DRONE])
                .battlefield(
                    P0,
                    &[
                        ULTRON_ARTIFICIAL_MALEVOLENCE,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                    ],
                )
                .hand(P0, &[ULTRON_DRONE])
                .actions(&[
                    ME.casts(ULTRON_DRONE),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.controls(ULTRON_DRONE, 2),
                ]),
        ],
    ),
    (
        VESUVA,
        &[
            Scenario::new("A copy of an opponent's Glimmerpost counts itself among the Loci")
                .interaction(&[GLIMMERPOST])
                .hand(P0, &[GLIMMERPOST, VESUVA])
                .hand(P1, &[GLIMMERPOST])
                .library(P0, &[ISLAND; 3])
                .library(P1, &[ISLAND; 3])
                .actions(&[
                    ME.plays(GLIMMERPOST),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.plays(GLIMMERPOST),
                    Resolve,
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.plays(VESUVA),
                    ME.picks_up_to(GLIMMERPOST),
                    Resolve,
                    ME.controls(GLIMMERPOST, 2),
                    ME.life(24),
                    THEM.life(22),
                ]),
        ],
    ),
    (
        ZADA_HEDRON_GRINDER,
        &[
            Scenario::new("Each copy that Zada makes has the text spliced onto the spell")
                .interaction(&[INTO_THE_FRAY, EVERMIND, PILLARFIELD_OX])
                .battlefield(
                    P0,
                    &[
                        MOUNTAIN,
                        ISLAND,
                        ISLAND,
                        ZADA_HEDRON_GRINDER,
                        PILLARFIELD_OX,
                    ],
                )
                .hand(P0, &[EVERMIND, INTO_THE_FRAY])
                .library(P0, &[ISLAND; 3])
                .actions(&[
                    ME.casts(INTO_THE_FRAY),
                    ME.picks_up_to(EVERMIND),
                    ME.targets(ZADA_HEDRON_GRINDER),
                    Resolve,
                    Resolve,
                    Resolve,
                    ME.has_cards(Zone::Hand, 3),
                ]),
        ],
    ),
    (
        CURSE_OF_ECHOES,
        &[
            Scenario::new("The player who is not cursed copies the spell and aims it back")
                .interaction(&[LIGHTNING_BOLT])
                .battlefield(P0, &[ISLAND; 5])
                .hand(P0, &[CURSE_OF_ECHOES])
                .battlefield(P1, &[MOUNTAIN])
                .hand(P1, &[LIGHTNING_BOLT])
                .library(P1, &[ISLAND; 2])
                .actions(&[
                    ME.casts(CURSE_OF_ECHOES),
                    ME.targets_player(THEM),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(LIGHTNING_BOLT),
                    THEM.targets_player(ME),
                    Resolve,
                    ME.yes(),
                    ME.targets_player(THEM),
                    Resolve,
                    Resolve,
                    ME.life(17),
                    THEM.life(17),
                ]),
        ],
    ),
    (
        THIEVING_SKYDIVER,
        &[
            Scenario::new("A copy of a kicked creature spell is kicked for the same X")
                .interaction(&[DOUBLE_MAJOR, SOL_RING, EXPEDITION_MAP])
                .battlefield(P0, &[ISLAND, ISLAND, ISLAND, FOREST, FOREST, FOREST])
                .hand(P0, &[THIEVING_SKYDIVER, DOUBLE_MAJOR])
                .battlefield(P1, &[SOL_RING, EXPEDITION_MAP])
                .actions(&[
                    kicks(THIEVING_SKYDIVER),
                    ME.x(1),
                    ME.casts(DOUBLE_MAJOR),
                    Resolve,
                    Resolve,
                    ME.targets(SOL_RING),
                    Resolve,
                    Resolve,
                    ME.targets(EXPEDITION_MAP),
                    Resolve,
                    ME.controls(SOL_RING, 1),
                    ME.controls(EXPEDITION_MAP, 1),
                ]),
        ],
    ),
    (
        HIVE_MIND,
        &[
            Scenario::new("Hive Mind gives the other player a copy to aim")
                .interaction(&[LIGHTNING_BOLT])
                .battlefield(P0, &[MOUNTAIN, HIVE_MIND])
                .hand(P0, &[LIGHTNING_BOLT])
                .actions(&[
                    ME.casts(LIGHTNING_BOLT),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.targets_player(ME),
                    Resolve,
                    Resolve,
                    ME.life(17),
                    THEM.life(17),
                ]),
        ],
    ),
];
