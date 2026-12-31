//! Costs that change who controls an ability's source, and permanents whose abilities, types or
//! host change before an effect reads them.

use crate::names::{
    ABDUCTION, ALPINE_MOON, APOCALYPSE_HYDRA, ATHREOS_GOD_OF_PASSAGE, AURA_GRAFT, BLOOD_SUN,
    CURSE_ARTIFACT, DARKSTEEL_CITADEL, EAGER_CADET, ENSLAVE, FELHIDE_MINOTAUR, FELIDAR_UMBRA,
    FOREST, FUGITIVE_WIZARD, GATHER_SPECIMENS, GRIZZLY_BEARS, HEAT_SHIMMER, HEIRLOOM_BLADE,
    HINTERLAND_LOGGER, INVIGORATE, ISLAND, JADE_MAGE, KITESAIL, KRARK_CLAN_IRONWORKS, LAY_CLAIM,
    LINGERING_DEATH, MARKOV_PATRICIAN, METALLIC_SLIVER, MINDS_EYE, MOUNTAIN, MURK_STRIDER,
    MYCOSYNTH_LATTICE, PHANTASMAL_IMAGE, PLAINS, PLATINUM_EMPERION, RAGING_RAVINE,
    RAMPAGING_FEROCIDON, RATCHET_BOMB, RAY_OF_COMMAND, REGAL_FORCE, RIPTIDE_DIRECTOR, SHATTER,
    SHOW_AND_TELL, SKILLED_ANIMATOR, STARFIELD_OF_NYX, SULFURIC_VORTEX, SWAMP, TWINFLAME, VIGOR,
    YIXLID_JAILER,
};
use vellum_card::{Castings, CounterKind, DecisionKind, FaceIx, Zone};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

const SAPROLING: &str = "Saproling Token";
/// The back face of Hinterland Logger.
const TIMBER_SHREDDER: &str = "Timber Shredder";

// The ability is on the stack under its activator's control before mana abilities are activated
// (CR 602.2a, 601.2g).
const JADE_MAGE_TEST: &[Scenario] =
    &[
        Scenario::new("Sacrificing Abduction for mana leaves its Jade Mage's ability with you")
            .interaction(&[ABDUCTION, KRARK_CLAN_IRONWORKS, MYCOSYNTH_LATTICE])
            .battlefield(
                P0,
                &[
                    KRARK_CLAN_IRONWORKS,
                    MYCOSYNTH_LATTICE,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                ],
            )
            .battlefield(P1, &[JADE_MAGE])
            .hand(P0, &[ABDUCTION])
            .actions(&[
                ME.casts(ABDUCTION),
                ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Resolve,
                Resolve,
                ME.controls(JADE_MAGE, 1),
                ME.activates(JADE_MAGE, 0),
                ME.picks(ABDUCTION),
                THEM.controls(JADE_MAGE, 1),
                ME.picks(ISLAND),
                ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Resolve,
                ME.controls(SAPROLING, 1),
                THEM.controls(SAPROLING, 0),
            ]),
    ];

// Whether a creature may be tapped for a cost is checked before mana abilities are activated
// (CR 601.2e, 602.5a), and its activator taps it whoever controls it by then (CR 107.5).
const RIPTIDE_DIRECTOR_TEST: &[Scenario] =
    &[
        Scenario::new("Sacrificing Enslave for mana still taps the Director it had taken")
            .interaction(&[
                ENSLAVE,
                KRARK_CLAN_IRONWORKS,
                MYCOSYNTH_LATTICE,
                FUGITIVE_WIZARD,
            ])
            .battlefield(
                P0,
                &[
                    KRARK_CLAN_IRONWORKS,
                    MYCOSYNTH_LATTICE,
                    FUGITIVE_WIZARD,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                ],
            )
            .battlefield(P1, &[RIPTIDE_DIRECTOR])
            .hand(P0, &[ENSLAVE])
            .library(P0, &[SWAMP; 5])
            .library(P1, &[ISLAND; 5])
            .actions(&[
                ME.casts(ENSLAVE),
                ME.targets(RIPTIDE_DIRECTOR),
                ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Resolve,
                ME.passes(),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Hand, 1),
                ME.activates(RIPTIDE_DIRECTOR, 0),
                ME.chooses(DecisionKind::PaymentPlan, KRARK_CLAN_IRONWORKS),
                ME.picks(ENSLAVE),
                THEM.controls(RIPTIDE_DIRECTOR, 1),
                ME.chooses(DecisionKind::PaymentPlan, KRARK_CLAN_IRONWORKS),
                ME.picks(SWAMP),
                ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                THEM.tapped(RIPTIDE_DIRECTOR, 1),
                Resolve,
                // The Fugitive Wizard is the only Wizard the activator still controls.
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];

// CR 303.4f
const LAY_CLAIM_TEST: &[Scenario] =
    &[
        Scenario::new("Lay Claim can't enchant the Regal Force entering with it")
            .interaction(&[SHOW_AND_TELL, REGAL_FORCE])
            .battlefield(P0, &[ISLAND; 3])
            .hand(P0, &[SHOW_AND_TELL, REGAL_FORCE])
            .hand(P1, &[LAY_CLAIM])
            .library(P0, &[FOREST; 2])
            .actions(&[
                ME.casts(SHOW_AND_TELL),
                ME.picks_up_to(REGAL_FORCE),
                THEM.picks_up_to(LAY_CLAIM),
                THEM.picks(ISLAND),
                THEM.controls(ISLAND, 1),
                ME.controls(REGAL_FORCE, 1),
                Resolve,
                ME.has(Zone::Hand, FOREST, 1),
            ]),
    ];

// The effect that changes the new permanent's controller applies before the one that makes it a
// copy (CR 616.1b), and a copy of an animated land is only the land (CR 707.2).
const GATHER_SPECIMENS_TEST: &[Scenario] =
    &[
        Scenario::new("Gather Specimens lets its caster choose what a taken Image copies")
            .interaction(&[PHANTASMAL_IMAGE, RAGING_RAVINE])
            .battlefield(
                P0,
                &[
                    RAGING_RAVINE,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    FOREST,
                    ISLAND,
                    ISLAND,
                ],
            )
            .battlefield(P1, &[ISLAND; 6])
            .hand(P0, &[PHANTASMAL_IMAGE, ISLAND])
            .hand(P1, &[GATHER_SPECIMENS])
            .actions(&[
                ME.activates(RAGING_RAVINE, 2),
                THEM.casts(GATHER_SPECIMENS),
                Resolve,
                ME.pt(RAGING_RAVINE, 3, 3),
                ME.casts(PHANTASMAL_IMAGE),
                Resolve,
                THEM.picks_up_to(RAGING_RAVINE),
                THEM.controls(RAGING_RAVINE, 1),
                THEM.tapped(RAGING_RAVINE, 1),
                THEM.creature(RAGING_RAVINE, false),
            ]),
    ];

// CR 301.5c
const HEIRLOOM_BLADE_TEST: &[Scenario] =
    &[
        Scenario::new("An animated Heirloom Blade can't equip itself")
            .interaction(&[SKILLED_ANIMATOR])
            .battlefield(P0, &[HEIRLOOM_BLADE, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[SKILLED_ANIMATOR])
            .actions(&[
                ME.casts(SKILLED_ANIMATOR),
                Resolve,
                Resolve,
                ME.pt(HEIRLOOM_BLADE, 5, 5),
                ME.activates(HEIRLOOM_BLADE, 2),
                ME.targets(HEIRLOOM_BLADE),
                Resolve,
                ME.pt(HEIRLOOM_BLADE, 5, 5),
                ME.pt(SKILLED_ANIMATOR, 1, 3),
            ]),
    ];

// Alpine Moon takes away the land's own abilities and no card type or power (CR 205.1b).
const ALPINE_MOON_TEST: &[Scenario] = &[Scenario::new(
    "Alpine Moon leaves an animated Darksteel Citadel a 5/5 that can be destroyed",
)
.interaction(&[DARKSTEEL_CITADEL, SKILLED_ANIMATOR, EAGER_CADET, SHATTER])
.battlefield(P0, &[DARKSTEEL_CITADEL, ISLAND, ISLAND, ISLAND])
.hand(P0, &[SKILLED_ANIMATOR, EAGER_CADET])
.library(P0, &[ISLAND; 3])
.battlefield(P1, &[MOUNTAIN; 3])
.hand(P1, &[ALPINE_MOON, SHATTER])
.library(P1, &[MOUNTAIN; 3])
.actions(&[
    ME.casts(SKILLED_ANIMATOR),
    Resolve,
    Resolve,
    advance_to(2, TurnStep::PrecombatMain),
    THEM.casts(ALPINE_MOON),
    Resolve,
    THEM.names(DARKSTEEL_CITADEL),
    ME.pt(DARKSTEEL_CITADEL, 5, 5),
    advance_to(3, TurnStep::PrecombatMain),
    // Only the Citadel can make the white mana.
    ME.casts(EAGER_CADET),
    Resolve,
    ME.tapped(DARKSTEEL_CITADEL, 1),
    ME.passes(),
    THEM.casts(SHATTER),
    ME.has(Zone::Graveyard, DARKSTEEL_CITADEL, 1),
])];

// A copy has the mana cost of what it copies (CR 707.2), except that a copy of the back face of a
// double-faced permanent has mana value 0 even if it has two faces itself (CR 712.6d).
const RATCHET_BOMB_TEST: &[Scenario] =
    &[
        Scenario::new("An empty Ratchet Bomb destroys a Saproling and a copy of a back face")
            .interaction(&[
                FELHIDE_MINOTAUR,
                TWINFLAME,
                HEAT_SHIMMER,
                HINTERLAND_LOGGER,
                JADE_MAGE,
            ])
            .battlefield(
                P0,
                &[
                    FELHIDE_MINOTAUR,
                    JADE_MAGE,
                    FOREST,
                    FOREST,
                    FOREST,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                ],
            )
            .permanents(P0, &[Permanent::new(HINTERLAND_LOGGER).transformed()])
            .hand(P0, &[TWINFLAME, HEAT_SHIMMER, MOUNTAIN])
            .battlefield(P1, &[RATCHET_BOMB])
            .actions(&[
                ME.activates(JADE_MAGE, 0),
                Resolve,
                ME.casts(TWINFLAME),
                ME.target_count(1),
                ME.targets(FELHIDE_MINOTAUR),
                Resolve,
                ME.casts(HEAT_SHIMMER),
                ME.targets(TIMBER_SHREDDER),
                Resolve,
                ME.controls(FELHIDE_MINOTAUR, 2),
                ME.controls(TIMBER_SHREDDER, 2),
                ME.controls(SAPROLING, 1),
                ME.passes(),
                THEM.activates(RATCHET_BOMB, 1),
                ME.controls(SAPROLING, 0),
                ME.controls(FELHIDE_MINOTAUR, 2),
                ME.controls(TIMBER_SHREDDER, 1),
            ]),
    ];

/// P0 casts Invigorate for the cost of an opponent gaining 3 life.
const INVIGORATE_FOR_LIFE: Action = Action::Cast {
    player: P0,
    card: INVIGORATE,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

// A cost of an opponent gaining life can't be paid if that player can't gain life (CR 119.7), but
// is paid when a replacement effect changes the gain (CR 118.11).
const INVIGORATE_TEST: &[Scenario] = &[
    Scenario::new("Invigorate isn't offered for life that Rampaging Ferocidon forbids")
        .interaction(&[RAMPAGING_FEROCIDON, EAGER_CADET])
        .battlefield(P0, &[FOREST, EAGER_CADET])
        .hand(P0, &[INVIGORATE])
        .battlefield(P1, &[RAMPAGING_FEROCIDON])
        .actions(&[
            // A player who can do nothing gets no priority in the main phase, so the first
            // decision is whether the Cadet attacks.
            ME.deciding(DecisionKind::Attacker, 2),
            ME.has(Zone::Hand, INVIGORATE, 1),
        ]),
    Scenario::new("Invigorate is cast though Sulfuric Vortex replaces the life its cost gives")
        .interaction(&[SULFURIC_VORTEX, METALLIC_SLIVER])
        .battlefield(P0, &[FOREST, METALLIC_SLIVER])
        .hand(P0, &[INVIGORATE])
        .battlefield(P1, &[SULFURIC_VORTEX])
        .actions(&[
            INVIGORATE_FOR_LIFE,
            Resolve,
            ME.pt(METALLIC_SLIVER, 5, 5),
            THEM.life(20),
            ME.tapped(FOREST, 0),
        ]),
];

// CR 113.7a, 702.15c
const APOCALYPSE_HYDRA_TEST: &[Scenario] =
    &[
        Scenario::new("A Hydra that died paying its last counter still deals lifelink damage")
            .interaction(&[FELIDAR_UMBRA])
            .permanents(
                P0,
                &[Permanent::new(APOCALYPSE_HYDRA).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P0, &[PLAINS, PLAINS, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[FELIDAR_UMBRA])
            .actions(&[
                ME.casts(FELIDAR_UMBRA),
                Resolve,
                ME.activates(APOCALYPSE_HYDRA, 2),
                ME.targets_player(THEM),
                ME.has(Zone::Graveyard, APOCALYPSE_HYDRA, 1),
                Resolve,
                THEM.life(19),
                ME.life(21),
            ]),
    ];

// Two effects that change whether Athreos is a creature apply in timestamp order (CR 613.7).
const STARFIELD_OF_NYX_TEST: &[Scenario] = &[
    Scenario::new("Starfield of Nyx makes an earlier Athreos a 3/3 creature")
        .interaction(&[ATHREOS_GOD_OF_PASSAGE, BLOOD_SUN])
        .battlefield(
            P0,
            &[
                ATHREOS_GOD_OF_PASSAGE,
                BLOOD_SUN,
                BLOOD_SUN,
                BLOOD_SUN,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .hand(P0, &[STARFIELD_OF_NYX])
        .actions(&[
            ME.creature(ATHREOS_GOD_OF_PASSAGE, false),
            ME.casts(STARFIELD_OF_NYX),
            Resolve,
            ME.creature(ATHREOS_GOD_OF_PASSAGE, true),
            ME.pt(ATHREOS_GOD_OF_PASSAGE, 3, 3),
        ]),
    Scenario::new("An Athreos later than Starfield of Nyx is no creature")
        .interaction(&[ATHREOS_GOD_OF_PASSAGE, BLOOD_SUN])
        .battlefield(
            P0,
            &[
                STARFIELD_OF_NYX,
                BLOOD_SUN,
                BLOOD_SUN,
                BLOOD_SUN,
                PLAINS,
                PLAINS,
                SWAMP,
            ],
        )
        .hand(P0, &[ATHREOS_GOD_OF_PASSAGE])
        .actions(&[
            ME.casts(ATHREOS_GOD_OF_PASSAGE),
            Resolve,
            ME.creature(BLOOD_SUN, true),
            ME.creature(ATHREOS_GOD_OF_PASSAGE, false),
        ]),
];

// The life gained is a result of the damage, not of the loss of life (CR 120.3f), so it happens
// though the other result can't (CR 101.3).
const PLATINUM_EMPERION_TEST: &[Scenario] =
    &[
        Scenario::new("Lifelink damage to Platinum Emperion's controller gains the attacker life")
            .interaction(&[MARKOV_PATRICIAN])
            .battlefield(P0, &[MARKOV_PATRICIAN])
            .permanents(P1, &[Permanent::new(PLATINUM_EMPERION).tapped()])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MARKOV_PATRICIAN),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(23),
                THEM.life(20),
            ]),
    ];

// Whether a card put into a graveyard triggers is checked right after it arrives (CR 603.10).
const MURK_STRIDER_TEST: &[Scenario] = &[
    Scenario::new("Vigor put into a graveyard under Yixlid Jailer doesn't trigger")
        .interaction(&[VIGOR, YIXLID_JAILER])
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[MURK_STRIDER])
        .battlefield(P1, &[YIXLID_JAILER])
        .exile(P1, &[VIGOR])
        .actions(&[
            ME.casts(MURK_STRIDER),
            Resolve,
            ME.targets(MURK_STRIDER),
            Resolve,
            ME.yes(),
            stack(0),
            THEM.has(Zone::Graveyard, VIGOR, 1),
            ME.has(Zone::Hand, MURK_STRIDER, 1),
        ]),
    Scenario::new("Vigor doesn't trigger though Yixlid Jailer leaves in the same resolution")
        .interaction(&[VIGOR, YIXLID_JAILER])
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[MURK_STRIDER])
        .battlefield(P1, &[YIXLID_JAILER])
        .exile(P1, &[VIGOR])
        .actions(&[
            ME.casts(MURK_STRIDER),
            Resolve,
            ME.targets(YIXLID_JAILER),
            Resolve,
            ME.yes(),
            stack(0),
            THEM.has(Zone::Graveyard, VIGOR, 1),
            THEM.has(Zone::Hand, YIXLID_JAILER, 1),
        ]),
];

// "That artifact" is the one whose controller's upkeep triggered the ability (CR 608.2k).
const CURSE_ARTIFACT_TEST: &[Scenario] =
    &[
        Scenario::new("Curse Artifact moved in response still asks for the artifact it was on")
            .interaction(&[MINDS_EYE, AURA_GRAFT, KITESAIL])
            .at(1, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[MINDS_EYE, KITESAIL, ISLAND, ISLAND])
            .hand(P0, &[AURA_GRAFT])
            .library(P0, &[ISLAND; 3])
            .battlefield(P1, &[SWAMP; 4])
            .hand(P1, &[CURSE_ARTIFACT])
            .library(P1, &[SWAMP; 3])
            .actions(&[
                THEM.casts(CURSE_ARTIFACT),
                THEM.targets(MINDS_EYE),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                ME.casts(AURA_GRAFT),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Graveyard, KITESAIL, 0),
                ME.has(Zone::Graveyard, MINDS_EYE, 1),
                ME.controls(KITESAIL, 1),
                ME.controls(CURSE_ARTIFACT, 1),
                ME.life(20),
            ]),
    ];

// "That player sacrifices that creature", which they can't once another player controls it
// (CR 701.21a).
const LINGERING_DEATH_TEST: &[Scenario] =
    &[
        Scenario::new("Lingering Death takes no creature that changed controllers in response")
            .interaction(&[RAY_OF_COMMAND])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[SWAMP, SWAMP, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[LINGERING_DEATH, RAY_OF_COMMAND])
            .library(P0, &[SWAMP; 3])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P1, &[SWAMP; 3])
            .actions(&[
                ME.casts(LINGERING_DEATH),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.passes(),
                THEM.done_attacking(),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.casts(RAY_OF_COMMAND),
                Resolve,
                ME.controls(GRIZZLY_BEARS, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CURSE_ARTIFACT, CURSE_ARTIFACT_TEST),
    (LINGERING_DEATH, LINGERING_DEATH_TEST),
    (JADE_MAGE, JADE_MAGE_TEST),
    (RIPTIDE_DIRECTOR, RIPTIDE_DIRECTOR_TEST),
    (LAY_CLAIM, LAY_CLAIM_TEST),
    (GATHER_SPECIMENS, GATHER_SPECIMENS_TEST),
    (HEIRLOOM_BLADE, HEIRLOOM_BLADE_TEST),
    (ALPINE_MOON, ALPINE_MOON_TEST),
    (RATCHET_BOMB, RATCHET_BOMB_TEST),
    (INVIGORATE, INVIGORATE_TEST),
    (APOCALYPSE_HYDRA, APOCALYPSE_HYDRA_TEST),
    (STARFIELD_OF_NYX, STARFIELD_OF_NYX_TEST),
    (PLATINUM_EMPERION, PLATINUM_EMPERION_TEST),
    (MURK_STRIDER, MURK_STRIDER_TEST),
];
