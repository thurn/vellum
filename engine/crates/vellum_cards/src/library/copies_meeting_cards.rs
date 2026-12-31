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

use crate::names;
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
        names::ABSORBING_MAN,
        &[
            Scenario::new("A creature that copies an enchantment has its ability as a creature")
                .interaction(&[names::IMPOSTOR_SYNDROME])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[names::ABSORBING_MAN, names::IMPOSTOR_SYNDROME])
                .actions(&[
                    ME.target_count(1),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(names::ABSORBING_MAN),
                    ME.chooses(DecisionKind::TriggerOrder, names::ABSORBING_MAN),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(16),
                    ME.controls(names::ABSORBING_MAN, 3),
                ]),
        ],
    ),
    (
        names::CLEVER_IMPERSONATOR,
        &[
            Scenario::new("A copy of an enchantment makes its own choice as it enters")
                .interaction(&[names::KINDRED_DISCOVERY, names::MEMNITE])
                .at(2, P1, TurnStep::PrecombatMain)
                .battlefield(P0, &[names::KINDRED_DISCOVERY])
                .battlefield(P1, &[names::ISLAND; 4])
                .hand(
                    P1,
                    &[
                        names::CLEVER_IMPERSONATOR,
                        names::ORNITHOPTER,
                        names::ORNITHOPTER,
                        names::MEMNITE,
                    ],
                )
                .library(P1, &[names::ISLAND; 4])
                .actions(&[
                    THEM.casts(names::CLEVER_IMPERSONATOR),
                    Resolve,
                    THEM.picks_up_to(names::KINDRED_DISCOVERY),
                    THEM.answers(DecisionKind::ChooseObject, Pick::Named { name: "Thopter" }),
                    THEM.casts(names::ORNITHOPTER),
                    Resolve,
                    Resolve,
                    THEM.casts(names::ORNITHOPTER),
                    Resolve,
                    Resolve,
                    THEM.casts(names::MEMNITE),
                    Resolve,
                    THEM.has_cards(Zone::Hand, 2),
                ]),
        ],
    ),
    (
        names::FAERIE_ARTISANS,
        &[
            Scenario::new("A creature keeps its sacrifice ability beside its token copy")
                .interaction(&[names::THRASHING_BRONTODON, names::ALPHA_MYR])
                .at(2, P1, TurnStep::PrecombatMain)
                .battlefield(P0, &[names::FAERIE_ARTISANS, names::ALPHA_MYR])
                .battlefield(P1, &[names::FOREST; 4])
                .hand(P1, &[names::THRASHING_BRONTODON])
                .actions(&[
                    THEM.casts(names::THRASHING_BRONTODON),
                    Resolve,
                    Resolve,
                    ME.controls(names::THRASHING_BRONTODON, 1),
                    THEM.activates(names::THRASHING_BRONTODON, 0),
                    THEM.targets(names::ALPHA_MYR),
                    Resolve,
                    ME.has(Zone::Graveyard, names::ALPHA_MYR, 1),
                    THEM.has(Zone::Graveyard, names::THRASHING_BRONTODON, 1),
                    ME.controls(names::THRASHING_BRONTODON, 1),
                ]),
        ],
    ),
    (
        names::COPY_ENCHANTMENT,
        &[
            Scenario::new(
                "A copy of an opponent's Crucible of Fire raises its controller's Dragon",
            )
            .interaction(&[names::CRUCIBLE_OF_FIRE, names::FURNACE_WHELP])
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::FURNACE_WHELP,
                ],
            )
            .hand(P0, &[names::COPY_ENCHANTMENT])
            .battlefield(P1, &[names::CRUCIBLE_OF_FIRE])
            .actions(&[
                ME.casts(names::COPY_ENCHANTMENT),
                Resolve,
                ME.picks_up_to(names::CRUCIBLE_OF_FIRE),
                ME.pt(names::FURNACE_WHELP, 5, 5),
            ]),
        ],
    ),
    (
        names::COPY_ENCHANTMENT,
        &[
            Scenario::new("A copy of an Aura attaches to a creature its controller chooses")
                .interaction(&[names::INFERNO_FIST])
                .battlefield(
                    P0,
                    &[
                        names::MOUNTAIN,
                        names::MOUNTAIN,
                        names::MOUNTAIN,
                        names::GEIST_OF_THE_MOORS,
                    ],
                )
                .hand(P0, &[names::INFERNO_FIST])
                .battlefield(
                    P1,
                    &[names::ISLAND, names::ISLAND, names::ISLAND, BEARS, BEARS],
                )
                .hand(P1, &[names::COPY_ENCHANTMENT])
                .library(P1, &[names::ISLAND; 2])
                .actions(&[
                    ME.casts(names::INFERNO_FIST),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(names::COPY_ENCHANTMENT),
                    Resolve,
                    THEM.picks_up_to(names::INFERNO_FIST),
                    THEM.chooses(DecisionKind::ChooseObject, BEARS),
                    ME.pt(names::GEIST_OF_THE_MOORS, 5, 1),
                    THEM.controls(names::INFERNO_FIST, 1),
                ]),
        ],
    ),
    (
        names::ECHOING_DEEPS,
        &[
            Scenario::new("A land that copies a Saga card in a graveyard starts its chapters")
                .interaction(&[names::URZAS_SAGA])
                .hand(P0, &[names::ECHOING_DEEPS])
                .graveyard(P0, &[names::URZAS_SAGA])
                .actions(&[
                    ME.plays(names::ECHOING_DEEPS),
                    ME.picks_up_to(names::URZAS_SAGA),
                    ME.tapped(names::URZAS_SAGA, 1),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: names::URZAS_SAGA,
                        kind: CounterKind::Lore,
                        count: 1,
                    }),
                ]),
        ],
    ),
    (
        names::CLONE,
        &[Scenario::new("A copy of a kicked creature was not kicked")
            .interaction(&[names::AETHER_FIGMENT, names::SHRIVEL])
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .hand(P0, &[names::AETHER_FIGMENT, names::CLONE, names::SHRIVEL])
            .actions(&[
                kicks(names::AETHER_FIGMENT),
                Resolve,
                ME.casts(names::CLONE),
                Resolve,
                ME.picks_up_to(names::AETHER_FIGMENT),
                ME.casts(names::SHRIVEL),
                Resolve,
                ME.controls(names::AETHER_FIGMENT, 1),
                ME.has(Zone::Graveyard, names::CLONE, 1),
            ])],
    ),
    (
        names::CLONE,
        &[Scenario::new(
            "A copy of a permanent spell keeps its X, and a copy of the permanent has none",
        )
        .interaction(&[names::ENDLESS_ONE, names::DOUBLE_MAJOR])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[names::ENDLESS_ONE, names::CLONE, names::DOUBLE_MAJOR])
        .actions(&[
            ME.casts(names::ENDLESS_ONE),
            ME.x(1),
            ME.casts(names::DOUBLE_MAJOR),
            Resolve,
            Resolve,
            Resolve,
            ME.controls(names::ENDLESS_ONE, 2),
            ME.casts(names::CLONE),
            Resolve,
            ME.picks_up_to(names::ENDLESS_ONE),
            ME.controls(names::ENDLESS_ONE, 2),
            ME.has(Zone::Graveyard, names::CLONE, 1),
        ])],
    ),
    (
        names::PALEONTOLOGISTS_PICK_AXE,
        &[
            Scenario::new("Equipping the front face of the Pick-Axe copies nothing")
                .interaction(&[names::FALKENRATH_NOBLE, names::ELVISH_MYSTIC])
                .battlefield(
                    P0,
                    &[
                        names::FOREST,
                        names::FOREST,
                        names::FOREST,
                        names::FALKENRATH_NOBLE,
                        names::ELVISH_MYSTIC,
                        names::PALEONTOLOGISTS_PICK_AXE,
                    ],
                )
                .actions(&[
                    ME.activates(names::PALEONTOLOGISTS_PICK_AXE, 1),
                    ME.targets(names::ELVISH_MYSTIC),
                    Resolve,
                    ME.controls(names::ELVISH_MYSTIC, 1),
                    ME.controls(names::FALKENRATH_NOBLE, 1),
                ]),
        ],
    ),
    (
        names::ELDRAZI_MIMIC,
        &[
            Scenario::new("Eldrazi Mimic takes the power and toughness of a colorless creature")
                .interaction(&[names::COMPOSITE_GOLEM])
                .battlefield(
                    P0,
                    &[
                        names::PLAINS,
                        names::PLAINS,
                        names::PLAINS,
                        names::PLAINS,
                        names::PLAINS,
                        names::PLAINS,
                        names::ELDRAZI_MIMIC,
                    ],
                )
                .hand(P0, &[names::COMPOSITE_GOLEM])
                .actions(&[
                    ME.casts(names::COMPOSITE_GOLEM),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.pt(names::ELDRAZI_MIMIC, 4, 4),
                ]),
        ],
    ),
    (
        names::INFINITE_REFLECTION,
        &[
            Scenario::new("A reanimated creature enters as a copy of the enchanted creature")
                .interaction(&[names::REANIMATE])
                .battlefield(
                    P0,
                    &[
                        names::ISLAND,
                        names::SWAMP,
                        names::SWAMP,
                        names::SWAMP,
                        names::SWAMP,
                        names::SWAMP,
                        names::SWAMP,
                        names::SWAMP,
                        names::SWAMP,
                        names::SWAMP,
                        BEARS,
                    ],
                )
                .hand(P0, &[names::REANIMATE, names::INFINITE_REFLECTION])
                .graveyard(P0, &[names::PILLARFIELD_OX])
                .actions(&[
                    ME.casts(names::INFINITE_REFLECTION),
                    Resolve,
                    Resolve,
                    ME.casts(names::REANIMATE),
                    Resolve,
                    ME.controls(BEARS, 2),
                ]),
        ],
    ),
    (
        names::ISOCHRON_SCEPTER,
        &[
            Scenario::new("Isochron Scepter exiles an instant as it enters")
                .interaction(&[names::LIGHTNING_BOLT])
                .battlefield(P0, &[names::FOREST; 4])
                .hand(P0, &[names::ISOCHRON_SCEPTER, names::LIGHTNING_BOLT])
                .actions(&[
                    ME.casts(names::ISOCHRON_SCEPTER),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Exile, names::LIGHTNING_BOLT, 1),
                    THEM.life(20),
                ]),
        ],
    ),
    (
        names::KIKI_JIKI_MIRROR_BREAKER,
        &[
            Scenario::new("A token copy of Voice of Resurgence is another Voice")
                .interaction(&[names::VOICE_OF_RESURGENCE])
                .battlefield(
                    P0,
                    &[names::KIKI_JIKI_MIRROR_BREAKER, names::VOICE_OF_RESURGENCE],
                )
                .actions(&[
                    ME.activates(names::KIKI_JIKI_MIRROR_BREAKER, 0),
                    Resolve,
                    ME.controls(names::VOICE_OF_RESURGENCE, 2),
                ]),
        ],
    ),
    (
        names::KIKI_JIKI_MIRROR_BREAKER,
        &[
            Scenario::new("A token another player controls by the end step is not sacrificed")
                .interaction(&[names::HUMBLE_DEFECTOR, names::BLUSTERSQUALL])
                .at(2, P1, TurnStep::Upkeep)
                .battlefield(P0, &[names::ISLAND])
                .hand(P0, &[names::BLUSTERSQUALL])
                .battlefield(
                    P1,
                    &[names::KIKI_JIKI_MIRROR_BREAKER, names::HUMBLE_DEFECTOR],
                )
                .library(P1, &[names::ISLAND; 4])
                .actions(&[
                    THEM.passes(),
                    ME.casts(names::BLUSTERSQUALL),
                    ME.targets(names::HUMBLE_DEFECTOR),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.activates(names::KIKI_JIKI_MIRROR_BREAKER, 0),
                    Resolve,
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    THEM.done_attacking(),
                    advance_to(2, TurnStep::PostcombatMain),
                    THEM.activates(names::HUMBLE_DEFECTOR, 0),
                    Resolve,
                    advance_to(3, TurnStep::Upkeep),
                    ME.controls(names::HUMBLE_DEFECTOR, 1),
                    THEM.controls(names::HUMBLE_DEFECTOR, 1),
                ]),
        ],
    ),
    (
        names::MIMIC_VAT,
        &[
            Scenario::new("A Clone that dies as a copy is exiled with Mimic Vat as a Clone")
                .interaction(&[names::CLONE, names::PHYREXIAN_VAULT])
                .battlefield(
                    P0,
                    &[
                        names::ISLAND,
                        names::ISLAND,
                        names::ISLAND,
                        names::ISLAND,
                        names::ISLAND,
                        names::ISLAND,
                        names::MIMIC_VAT,
                        names::PHYREXIAN_VAULT,
                    ],
                )
                .hand(P0, &[names::CLONE])
                .library(P0, &[names::ISLAND; 4])
                .battlefield(P1, &[BEARS])
                .library(P1, &[names::ISLAND; 4])
                .actions(&[
                    ME.casts(names::CLONE),
                    Resolve,
                    ME.picks_up_to(BEARS),
                    ME.activates(names::PHYREXIAN_VAULT, 0),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Exile, names::CLONE, 1),
                ]),
        ],
    ),
    (
        names::PHANTASMAL_IMAGE,
        &[
            Scenario::new("A copy of Howling Banshee makes each player lose life again")
                .interaction(&[names::HOWLING_BANSHEE])
                .battlefield(P0, &[names::ISLAND, names::ISLAND])
                .hand(P0, &[names::PHANTASMAL_IMAGE])
                .battlefield(P1, &[names::HOWLING_BANSHEE])
                .actions(&[
                    ME.casts(names::PHANTASMAL_IMAGE),
                    Resolve,
                    ME.picks_up_to(names::HOWLING_BANSHEE),
                    Resolve,
                    ME.controls(names::HOWLING_BANSHEE, 1),
                    ME.life(17),
                    THEM.life(17),
                ]),
        ],
    ),
    (
        names::PHANTASMAL_IMAGE,
        &[
            Scenario::new("A copy of a transformed creature is its back face and dies to a spell")
                .interaction(&[
                    names::HUNTMASTER_OF_THE_FELLS,
                    names::ASCETICISM,
                    names::TITANIC_GROWTH,
                ])
                .battlefield(P0, &[names::HUNTMASTER_OF_THE_FELLS, names::ASCETICISM])
                .battlefield(
                    P1,
                    &[names::ISLAND, names::ISLAND, names::FOREST, names::FOREST],
                )
                .hand(P1, &[names::PHANTASMAL_IMAGE, names::TITANIC_GROWTH])
                .library(P0, &[names::ISLAND; 3])
                .library(P1, &[names::ISLAND; 3])
                .actions(&[
                    ME.done_attacking(),
                    advance_to(2, TurnStep::Upkeep),
                    Resolve,
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(names::PHANTASMAL_IMAGE),
                    Resolve,
                    THEM.picks_up_to(names::RAVAGER_OF_THE_FELLS),
                    THEM.pt(names::RAVAGER_OF_THE_FELLS, 4, 4),
                    THEM.casts(names::TITANIC_GROWTH),
                    Resolve,
                    Resolve,
                    THEM.controls(names::RAVAGER_OF_THE_FELLS, 0),
                    THEM.has(Zone::Graveyard, names::PHANTASMAL_IMAGE, 1),
                    THEM.has(Zone::Graveyard, names::TITANIC_GROWTH, 1),
                ]),
        ],
    ),
    (
        names::HARMONIC_SLIVER,
        &[
            Scenario::new("Each Sliver gives a new Sliver another instance of its ability")
                .interaction(&[names::ALLOY_MYR, names::KITESAIL])
                .battlefield(P0, &[names::FOREST, names::PLAINS, names::PLAINS])
                .hand(P0, &[names::HARMONIC_SLIVER])
                .battlefield(
                    P1,
                    &[names::ALLOY_MYR, names::KITESAIL, names::HARMONIC_SLIVER],
                )
                .actions(&[
                    ME.casts(names::HARMONIC_SLIVER),
                    Resolve,
                    ME.targets(names::ALLOY_MYR),
                    ME.targets(names::KITESAIL),
                    Resolve,
                    Resolve,
                    THEM.has(Zone::Graveyard, names::ALLOY_MYR, 1),
                    THEM.has(Zone::Graveyard, names::KITESAIL, 1),
                ]),
        ],
    ),
    (
        names::DEADBRIDGE_CHANT,
        &[
            Scenario::new("Deadbridge Chant returns Progenitor Mimic, which copies as it enters")
                .interaction(&[names::PROGENITOR_MIMIC])
                .battlefield(
                    P0,
                    &[
                        names::SWAMP,
                        names::SWAMP,
                        names::SWAMP,
                        names::FOREST,
                        names::FOREST,
                        names::FOREST,
                        BEARS,
                    ],
                )
                .hand(P0, &[names::DEADBRIDGE_CHANT])
                .library(
                    P0,
                    &[
                        names::PROGENITOR_MIMIC,
                        names::PROGENITOR_MIMIC,
                        names::PROGENITOR_MIMIC,
                        names::PROGENITOR_MIMIC,
                        names::PROGENITOR_MIMIC,
                        names::PROGENITOR_MIMIC,
                        names::PROGENITOR_MIMIC,
                        names::PROGENITOR_MIMIC,
                        names::PROGENITOR_MIMIC,
                        names::PROGENITOR_MIMIC,
                        names::ISLAND,
                        names::ISLAND,
                    ],
                )
                .library(P1, &[names::ISLAND; 3])
                .actions(&[
                    ME.casts(names::DEADBRIDGE_CHANT),
                    Resolve,
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.picks_up_to(BEARS),
                    ME.controls(BEARS, 2),
                    ME.has(Zone::Graveyard, names::PROGENITOR_MIMIC, 9),
                ]),
        ],
    ),
    (
        names::ULTRON_ARTIFICIAL_MALEVOLENCE,
        &[
            Scenario::new("Ultron makes a token copy of an artifact creature that enters")
                .interaction(&[names::ULTRON_DRONE])
                .battlefield(
                    P0,
                    &[
                        names::ULTRON_ARTIFICIAL_MALEVOLENCE,
                        names::ISLAND,
                        names::ISLAND,
                        names::ISLAND,
                        names::ISLAND,
                        names::ISLAND,
                    ],
                )
                .hand(P0, &[names::ULTRON_DRONE])
                .actions(&[
                    ME.casts(names::ULTRON_DRONE),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.controls(names::ULTRON_DRONE, 2),
                ]),
        ],
    ),
    (
        names::VESUVA,
        &[
            Scenario::new("A copy of an opponent's Glimmerpost counts itself among the Loci")
                .interaction(&[names::GLIMMERPOST])
                .hand(P0, &[names::GLIMMERPOST, names::VESUVA])
                .hand(P1, &[names::GLIMMERPOST])
                .library(P0, &[names::ISLAND; 3])
                .library(P1, &[names::ISLAND; 3])
                .actions(&[
                    ME.plays(names::GLIMMERPOST),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.plays(names::GLIMMERPOST),
                    Resolve,
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.plays(names::VESUVA),
                    ME.picks_up_to(names::GLIMMERPOST),
                    Resolve,
                    ME.controls(names::GLIMMERPOST, 2),
                    ME.life(24),
                    THEM.life(22),
                ]),
        ],
    ),
    (
        names::ZADA_HEDRON_GRINDER,
        &[
            Scenario::new("Each copy that Zada makes has the text spliced onto the spell")
                .interaction(&[names::INTO_THE_FRAY, names::EVERMIND, names::PILLARFIELD_OX])
                .battlefield(
                    P0,
                    &[
                        names::MOUNTAIN,
                        names::ISLAND,
                        names::ISLAND,
                        names::ZADA_HEDRON_GRINDER,
                        names::PILLARFIELD_OX,
                    ],
                )
                .hand(P0, &[names::EVERMIND, names::INTO_THE_FRAY])
                .library(P0, &[names::ISLAND; 3])
                .actions(&[
                    ME.casts(names::INTO_THE_FRAY),
                    ME.picks_up_to(names::EVERMIND),
                    ME.targets(names::ZADA_HEDRON_GRINDER),
                    Resolve,
                    Resolve,
                    Resolve,
                    ME.has_cards(Zone::Hand, 3),
                ]),
        ],
    ),
    (
        names::CURSE_OF_ECHOES,
        &[
            Scenario::new("The player who is not cursed copies the spell and aims it back")
                .interaction(&[names::LIGHTNING_BOLT])
                .battlefield(P0, &[names::ISLAND; 5])
                .hand(P0, &[names::CURSE_OF_ECHOES])
                .battlefield(P1, &[names::MOUNTAIN])
                .hand(P1, &[names::LIGHTNING_BOLT])
                .library(P1, &[names::ISLAND; 2])
                .actions(&[
                    ME.casts(names::CURSE_OF_ECHOES),
                    ME.targets_player(THEM),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(names::LIGHTNING_BOLT),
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
        names::THIEVING_SKYDIVER,
        &[
            Scenario::new("A copy of a kicked creature spell is kicked for the same X")
                .interaction(&[names::DOUBLE_MAJOR, names::SOL_RING, names::EXPEDITION_MAP])
                .battlefield(
                    P0,
                    &[
                        names::ISLAND,
                        names::ISLAND,
                        names::ISLAND,
                        names::FOREST,
                        names::FOREST,
                        names::FOREST,
                    ],
                )
                .hand(P0, &[names::THIEVING_SKYDIVER, names::DOUBLE_MAJOR])
                .battlefield(P1, &[names::SOL_RING, names::EXPEDITION_MAP])
                .actions(&[
                    kicks(names::THIEVING_SKYDIVER),
                    ME.x(1),
                    ME.casts(names::DOUBLE_MAJOR),
                    Resolve,
                    Resolve,
                    ME.targets(names::SOL_RING),
                    Resolve,
                    Resolve,
                    ME.targets(names::EXPEDITION_MAP),
                    Resolve,
                    ME.controls(names::SOL_RING, 1),
                    ME.controls(names::EXPEDITION_MAP, 1),
                ]),
        ],
    ),
    (
        names::HIVE_MIND,
        &[
            Scenario::new("Hive Mind gives the other player a copy to aim")
                .interaction(&[names::LIGHTNING_BOLT])
                .battlefield(P0, &[names::MOUNTAIN, names::HIVE_MIND])
                .hand(P0, &[names::LIGHTNING_BOLT])
                .actions(&[
                    ME.casts(names::LIGHTNING_BOLT),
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
