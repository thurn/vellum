//! Payments and copies made as a spell is cast: extort's drain as its controller casts a spell
//! ([CR 702.101a]), squad's token copies for each time its cost was paid ([CR 702.157a]),
//! conspire's copy for tapping two creatures that share a color with the spell
//! ([CR 702.78a]), and demonstrate's copies for its controller and a chosen opponent
//! ([CR 702.144a]). Also permanents that enter as copies with a name of their own or of a card
//! in a graveyard, and copies of abilities on the stack.
//!
//! [CR 702.101a]: https://yawgatog.com/resources/magic-rules/#R702101a
//! [CR 702.157a]: https://yawgatog.com/resources/magic-rules/#R702157a
//! [CR 702.78a]: https://yawgatog.com/resources/magic-rules/#R70278a
//! [CR 702.144a]: https://yawgatog.com/resources/magic-rules/#R702144a

use vellum_engine::card::{Castings, FaceIx, Subtype};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::prelude::Action;
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};

use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

/// Syndic of Tithes's extort, paid with the Plains as Lightning Bolt is cast: the trigger
/// resolves first, then the Bolt.
pub const EXTORT: &[Scenario] =
    &[
        Scenario::new("Extort drains the opponent as its controller casts Lightning Bolt")
            .interaction(&[names::LIGHTNING_BOLT])
            .battlefield(
                P0,
                &[names::SYNDIC_OF_TITHES, names::MOUNTAIN, names::PLAINS],
            )
            .hand(P0, &[names::LIGHTNING_BOLT])
            .actions(&[
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                THEM.life(19),
                ME.life(21),
                Resolve,
                THEM.life(16),
            ]),
    ];

/// Powder Ganger cast with its squad cost paid twice: the Ganger and its two token copies
/// enter, and the Ganger's own trigger destroys the artifact.
pub const SQUAD: &[Scenario] =
    &[
        Scenario::new("Squad paid twice makes two token copies of the creature")
            .battlefield(P0, &[names::MOUNTAIN; 7])
            .battlefield(P1, &[props::ARTIFACT.card])
            .hand(P0, &[names::POWDER_GANGER])
            .actions(&[
                ME.casts(names::POWDER_GANGER),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.tapped(names::MOUNTAIN, 7),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, names::POWDER_GANGER),
                ME.target_count(1),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.controls(names::POWDER_GANGER, 3),
                THEM.has(Zone::Graveyard, props::ARTIFACT.card, 1),
            ]),
    ];

/// Ruthless Radrat cast with its nonmana squad cost paid twice: eight graveyard cards are
/// exiled and two token copies enter simultaneously.
pub const NONMANA_SQUAD: &[Scenario] =
    &[
        Scenario::new("Nonmana squad paid twice exiles eight graveyard cards and makes two copies")
            .battlefield(P0, &[names::SWAMP; 3])
            .graveyard(P0, &[names::SWAMP; 8])
            .hand(P0, &[names::RUTHLESS_RADRAT])
            .actions(&[
                ME.casts(names::RUTHLESS_RADRAT),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                Resolve,
                Resolve,
                ME.controls(names::RUTHLESS_RADRAT, 3),
                ME.has(Zone::Graveyard, names::SWAMP, 0),
                ME.has(Zone::Exile, names::SWAMP, 8),
            ]),
    ];

/// Ghastly Discovery cast with conspire, tapping the two blue Sambars.
const CONSPIRED: Action = Action::Cast {
    player: P0,
    card: names::GHASTLY_DISCOVERY,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// Ghastly Discovery conspired: the copy draws two and discards one, then the spell does the
/// same, so P0 draws four cards and discards two.
pub const CONSPIRE: &[Scenario] =
    &[
        Scenario::new("Ghastly Discovery conspired draws four cards and discards two")
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    props::VANILLA.card,
                    props::VANILLA.card,
                ],
            )
            .hand(P0, &[names::GHASTLY_DISCOVERY])
            .library(
                P0,
                &[names::PLAINS, names::SWAMP, names::FOREST, names::MOUNTAIN],
            )
            .actions(&[
                CONSPIRED,
                ME.tapped(props::VANILLA.card, 2),
                stack(2),
                Resolve,
                stack(2),
                Resolve,
                ME.picks(names::PLAINS),
                Resolve,
                ME.picks(names::SWAMP),
                ME.has(Zone::Graveyard, names::PLAINS, 1),
                ME.has(Zone::Graveyard, names::SWAMP, 1),
                ME.has(Zone::Hand, names::FOREST, 1),
                ME.has(Zone::Hand, names::MOUNTAIN, 1),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];

/// Excavation Technique demonstrated against three nonland permanents: each of the two copies
/// and the spell destroys one, and each permanent's controller creates two Treasures.
pub const DEMONSTRATE: &[Scenario] =
    &[
        Scenario::new("Excavation Technique demonstrated destroys three permanents")
            .battlefield(
                P0,
                &[
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    props::VANILLA.card,
                ],
            )
            .battlefield(P1, &[props::FLIER.card, props::GREEN_CREATURE.card])
            .hand(P0, &[names::EXCAVATION_TECHNIQUE])
            .actions(&[
                ME.casts(names::EXCAVATION_TECHNIQUE),
                ME.targets(props::FLIER.card),
                Resolve,
                ME.yes(),
                ME.targets(props::GREEN_CREATURE.card),
                THEM.targets(props::VANILLA.card),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(props::VANILLA.card, 0),
                THEM.controls(props::FLIER.card, 0),
                THEM.controls(props::GREEN_CREATURE.card, 0),
                ME.controls(crate::tokens::TREASURE_TOKEN, 2),
                THEM.controls(crate::tokens::TREASURE_TOKEN, 4),
            ]),
    ];

/// Chameleon's exception, "except his name is Chameleon, Master of Disguise" ([CR 707.9b]):
/// "The final set of values for that characteristic becomes part of the copiable values of the
/// copy." So the legend rule ([CR 704.5j]) never puts him beside the legendary creature he
/// copies, and a copy of the copy has his name.
///
/// [CR 704.5j]: https://yawgatog.com/resources/magic-rules/#R7045j
/// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
pub const COPY_NAME: &[Scenario] = &[
    Scenario::new("Chameleon copies a legendary creature and keeps his own name")
        .interaction(&[names::THALIA_GUARDIAN_OF_THRABEN])
        .battlefield(P0, &[names::ISLAND; 4])
        .permanents(P0, THALIA)
        .hand(P0, &[names::CHAMELEON_MASTER_OF_DISGUISE])
        .actions(&[
            ME.casts(names::CHAMELEON_MASTER_OF_DISGUISE),
            Resolve,
            ME.picks_up_to(names::THALIA_GUARDIAN_OF_THRABEN),
            ME.controls(names::THALIA_GUARDIAN_OF_THRABEN, 1),
            ME.controls(names::CHAMELEON_MASTER_OF_DISGUISE, 1),
            ME.pt(names::CHAMELEON_MASTER_OF_DISGUISE, 2, 1),
        ]),
    Scenario::new("A copy of Chameleon's copy has his name, so the legend rule keeps one")
        .interaction(&[
            names::THALIA_GUARDIAN_OF_THRABEN,
            names::QUICKSILVER_GARGANTUAN,
        ])
        .battlefield(P0, &[names::ISLAND; 11])
        .permanents(P0, THALIA)
        .hand(
            P0,
            &[
                names::CHAMELEON_MASTER_OF_DISGUISE,
                names::QUICKSILVER_GARGANTUAN,
            ],
        )
        .actions(&[
            ME.casts(names::CHAMELEON_MASTER_OF_DISGUISE),
            Resolve,
            ME.picks_up_to(names::THALIA_GUARDIAN_OF_THRABEN),
            ME.casts(names::QUICKSILVER_GARGANTUAN),
            Resolve,
            ME.picks_up_to(names::CHAMELEON_MASTER_OF_DISGUISE),
            ME.picks(names::CHAMELEON_MASTER_OF_DISGUISE),
            ME.controls(names::THALIA_GUARDIAN_OF_THRABEN, 1),
            ME.controls(names::CHAMELEON_MASTER_OF_DISGUISE, 1),
        ]),
];

/// A legendary creature to copy: a 2/1.
const THALIA: &[Permanent] = &[Permanent::new(names::THALIA_GUARDIAN_OF_THRABEN)];

/// Superior Spider-Man enters as a copy of a creature card in either graveyard
/// ([CR 707.5]): "An object that enters the battlefield “as a copy” or “that's a copy” of
/// another object becomes a copy as it enters the battlefield." His "When you do" ability then
/// exiles that card ([CR 603.12]), if it is still there.
///
/// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
/// [CR 707.5]: https://yawgatog.com/resources/magic-rules/#R7075
pub const COPY_FROM_GRAVEYARD: &[Scenario] = &[
    Scenario::new("Superior Spider-Man copies an opponent's dead creature and exiles it")
        .battlefield(P0, SPIDER_LANDS)
        .hand(P0, &[names::SUPERIOR_SPIDER_MAN])
        .graveyard(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(names::SUPERIOR_SPIDER_MAN),
            Resolve,
            ME.picks_up_to(props::FLIER.card),
            ME.controls(names::SUPERIOR_SPIDER_MAN, 1),
            ME.pt(names::SUPERIOR_SPIDER_MAN, 4, 4),
            ME.has_subtype(names::SUPERIOR_SPIDER_MAN, Subtype::Spirit, true),
            ME.has_subtype(names::SUPERIOR_SPIDER_MAN, Subtype::Hero, true),
            stack(1),
            THEM.has(Zone::Graveyard, props::FLIER.card, 1),
            Resolve,
            THEM.has(Zone::Exile, props::FLIER.card, 1),
        ]),
    Scenario::new("Superior Spider-Man may enter as himself")
        .battlefield(P0, SPIDER_LANDS)
        .hand(P0, &[names::SUPERIOR_SPIDER_MAN])
        .graveyard(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(names::SUPERIOR_SPIDER_MAN),
            Resolve,
            ME.done_picking(),
            ME.has_subtype(names::SUPERIOR_SPIDER_MAN, Subtype::Spirit, false),
            stack(0),
            THEM.has(Zone::Graveyard, props::FLIER.card, 1),
        ]),
    Scenario::new("Superior Spider-Man enters with the counters the copied card enters with")
        .interaction(&[names::ADAPTIVE_SHIMMERER])
        .battlefield(P0, SPIDER_LANDS)
        .hand(P0, &[names::SUPERIOR_SPIDER_MAN])
        .graveyard(P0, &[names::ADAPTIVE_SHIMMERER])
        .actions(&[
            ME.casts(names::SUPERIOR_SPIDER_MAN),
            Resolve,
            ME.picks_up_to(names::ADAPTIVE_SHIMMERER),
            ME.pt(names::SUPERIOR_SPIDER_MAN, 7, 7),
            ME.counters(names::SUPERIOR_SPIDER_MAN, CounterKind::PlusOne, 3),
            Resolve,
            ME.has(Zone::Exile, names::ADAPTIVE_SHIMMERER, 1),
        ]),
    Scenario::new("Superior Spider-Man copies a card with X as though X were 0")
        .interaction(&[names::ENDLESS_ONE])
        .battlefield(P0, SPIDER_LANDS)
        .hand(P0, &[names::SUPERIOR_SPIDER_MAN])
        .graveyard(P0, &[names::ENDLESS_ONE])
        .actions(&[
            ME.casts(names::SUPERIOR_SPIDER_MAN),
            Resolve,
            ME.picks_up_to(names::ENDLESS_ONE),
            ME.pt(names::SUPERIOR_SPIDER_MAN, 4, 4),
            ME.counters(names::SUPERIOR_SPIDER_MAN, CounterKind::PlusOne, 0),
            Resolve,
            ME.has(Zone::Exile, names::ENDLESS_ONE, 1),
        ]),
    // The copied Gravedigger's own trigger returns the Gravedigger card first, so the "When
    // you do" ability finds no card to exile.
    Scenario::new("Superior Spider-Man exiles nothing once the copied card has left")
        .interaction(&[names::GRAVEDIGGER])
        .battlefield(P0, SPIDER_LANDS)
        .hand(P0, &[names::SUPERIOR_SPIDER_MAN])
        .graveyard(P0, &[names::GRAVEDIGGER])
        .actions(&[
            ME.casts(names::SUPERIOR_SPIDER_MAN),
            Resolve,
            ME.picks_up_to(names::GRAVEDIGGER),
            ME.chooses(DecisionKind::TriggerOrder, names::SUPERIOR_SPIDER_MAN),
            Resolve,
            ME.yes(),
            stack(1),
            ME.has(Zone::Exile, names::GRAVEDIGGER, 0),
            Resolve,
            ME.has(Zone::Hand, names::GRAVEDIGGER, 1),
            ME.has(Zone::Exile, names::GRAVEDIGGER, 0),
        ]),
];

/// The lands that cast Superior Spider-Man.
const SPIDER_LANDS: &[&str] = &[names::ISLAND, names::ISLAND, names::SWAMP, names::SWAMP];

/// Peter Parker's Camera copies an ability on the stack ([CR 707.10]): "To copy a spell,
/// activated ability, or triggered ability means to put a copy of it onto the stack". The cost
/// of a copied activated ability is not paid again, the copy may have a new target, and only an
/// ability its controller controls is a target.
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
pub const COPY_ABILITY: &[Scenario] = &[
    Scenario::new("Peter Parker's Camera copies an activated ability with a new target")
        .interaction(&[names::PRODIGAL_SORCERER])
        .battlefield(
            P0,
            &[names::PRODIGAL_SORCERER, names::ISLAND, names::ISLAND],
        )
        .permanents(P0, CAMERA)
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.activates(names::PRODIGAL_SORCERER, 0),
            ME.targets_player(THEM),
            ME.activates(names::PETER_PARKERS_CAMERA, 1),
            ME.counters(names::PETER_PARKERS_CAMERA, CounterKind::Film, 2),
            Resolve,
            ME.targets(props::FLIER.card),
            stack(2),
            Resolve,
            THEM.has(Zone::Graveyard, props::FLIER.card, 1),
            THEM.life(20),
            Resolve,
            THEM.life(19),
        ]),
    Scenario::new("Peter Parker's Camera copies a triggered ability")
        .interaction(&[names::ELVISH_VISIONARY])
        .battlefield(P0, &[names::FOREST; 4])
        .permanents(P0, CAMERA)
        .hand(P0, &[names::ELVISH_VISIONARY])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(names::ELVISH_VISIONARY),
            Resolve,
            ME.activates(names::PETER_PARKERS_CAMERA, 1),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 2),
        ]),
    Scenario::new("Peter Parker's Camera can't copy an opponent's ability")
        .interaction(&[names::PRODIGAL_SORCERER])
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .permanents(P0, CAMERA)
        .battlefield(P1, &[names::PRODIGAL_SORCERER])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.activates(names::PRODIGAL_SORCERER, 0),
            THEM.targets_player(ME),
            ME.can_activate(names::PETER_PARKERS_CAMERA, false),
        ]),
];

const GOGO: &str = names::GOGO_MASTER_OF_MIMICRY;

/// Gogo's "Copy target activated or triggered ability you control X times. You may choose new
/// targets for the copies. This ability can't be copied and X can't be 0."
/// ([CR 707.10](https://yawgatog.com/resources/magic-rules/#R70710)). Each copy may have a target
/// of its own. An effect that copies abilities may target Gogo's, and makes no copy of it
/// ([CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012)).
pub const COPY_ABILITY_TIMES: &[Scenario] = &[
    Scenario::new("Gogo copies an ability twice, each copy with a target of its own")
        .interaction(&[names::PRODIGAL_SORCERER])
        .battlefield(
            P0,
            &[
                GOGO,
                names::PRODIGAL_SORCERER,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.activates(names::PRODIGAL_SORCERER, 0),
            ME.targets_player(THEM),
            ME.activates(GOGO, 0),
            // 1 or 2 with four lands: X can't be 0.
            ME.deciding(DecisionKind::X, 2),
            ME.x(2),
            Resolve,
            ME.targets(props::FLIER.card),
            ME.targets_player(THEM),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, props::FLIER.card, 1),
            THEM.life(18),
        ]),
    Scenario::new("Peter Parker's Camera targets Gogo's ability and makes no copy of it")
        .interaction(&[names::PRODIGAL_SORCERER, names::PETER_PARKERS_CAMERA])
        .battlefield(
            P0,
            &[
                GOGO,
                names::PRODIGAL_SORCERER,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .permanents(P0, CAMERA)
        .actions(&[
            ME.activates(names::PRODIGAL_SORCERER, 0),
            ME.targets_player(THEM),
            ME.activates(GOGO, 0),
            ME.x(1),
            ME.activates(names::PETER_PARKERS_CAMERA, 1),
            ME.targets(GOGO),
            Resolve,
            stack(2),
            Resolve,
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(18),
        ]),
];

/// The Camera with the three film counters it enters with.
const CAMERA: &[Permanent] =
    &[Permanent::new(names::PETER_PARKERS_CAMERA).counters(CounterKind::Film, 3)];

/// A copy of "that creature" is made though it has left the battlefield before the ability
/// resolves ([CR 608.2h]): "the effect uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const COPIES_WHAT_LEFT: &[Scenario] =
    &[
        Scenario::new("Necroduality copies a Zombie destroyed before its ability resolves")
            .interaction(&[names::DREGSCAPE_ZOMBIE, names::LIGHTNING_BOLT])
            .battlefield(
                P0,
                &[
                    names::NECRODUALITY,
                    names::SWAMP,
                    names::SWAMP,
                    names::MOUNTAIN,
                ],
            )
            .hand(P0, &[names::DREGSCAPE_ZOMBIE, names::LIGHTNING_BOLT])
            .actions(&[
                ME.casts(names::DREGSCAPE_ZOMBIE),
                Resolve,
                stack(1),
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets(names::DREGSCAPE_ZOMBIE),
                Resolve,
                ME.has(Zone::Graveyard, names::DREGSCAPE_ZOMBIE, 1),
                ME.controls(names::DREGSCAPE_ZOMBIE, 0),
                Resolve,
                ME.controls(names::DREGSCAPE_ZOMBIE, 1),
            ]),
    ];

const MIRRORWING: &str = names::MIRRORWING_DRAGON;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const GROWTH: &str = names::BATTLEGROWTH;

/// "That player copies that spell for each other creature they control that the spell could
/// target" ([CR 707.10d]): the caster's creatures, whoever controls the Dragon.
///
/// [CR 707.10d]: https://yawgatog.com/resources/magic-rules/#R70710d
pub const COPIES_FOR_THE_CASTER: &[Scenario] = &[
    Scenario::new("Mirrorwing copies the opponent's spell for each of the opponent's creatures")
        .interaction(&[GROWTH])
        .battlefield(P0, &[MIRRORWING, BEARS])
        .battlefield(P1, &[BEARS, WOLF, names::FOREST])
        .hand(P1, &[GROWTH])
        .actions(&[
            THEM.casts(GROWTH),
            THEM.targets(MIRRORWING),
            stack(2),
            Resolve,
            // The caster orders the copies: the one put on the stack first resolves last.
            THEM.picks(BEARS),
            stack(3),
            Resolve,
            THEM.counters(WOLF, CounterKind::PlusOne, 1),
            THEM.counters(BEARS, CounterKind::PlusOne, 0),
            Resolve,
            THEM.counters(BEARS, CounterKind::PlusOne, 1),
            Resolve,
            ME.counters(MIRRORWING, CounterKind::PlusOne, 1),
            ME.counters(BEARS, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Mirrorwing's caster gets the copies of a spell another player has taken")
        .interaction(&[GROWTH, names::INVERT_POLARITY])
        // A seed whose first coin flip is won.
        .seed(0)
        .battlefield(
            P0,
            &[MIRRORWING, names::ISLAND, names::ISLAND, names::MOUNTAIN],
        )
        .hand(P0, &[names::INVERT_POLARITY])
        // A second spell keeps its caster asked for priority before each object resolves.
        .battlefield(P1, &[BEARS, names::FOREST, names::FOREST])
        .hand(P1, &[GROWTH, GROWTH])
        .actions(&[
            THEM.casts(GROWTH),
            THEM.targets(MIRRORWING),
            THEM.passes(),
            ME.casts(names::INVERT_POLARITY),
            stack(3),
            Resolve,
            ME.targets(MIRRORWING),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            THEM.counters(BEARS, CounterKind::PlusOne, 1),
            Resolve,
            ME.counters(MIRRORWING, CounterKind::PlusOne, 1),
        ]),
    // "Each other creature" is other than Mirrorwing, so the creature that the spell targets by
    // then gets a copy as well. With one eligible creature, neither oracle needs to name a
    // copy in a stack-order prompt.
    Scenario::new("Mirrorwing copies a spell for the creature it was redirected to as well")
        .interaction(&[GROWTH, names::REDIRECT])
        .battlefield(
            P0,
            &[
                MIRRORWING,
                BEARS,
                names::FOREST,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[GROWTH, names::REDIRECT])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(MIRRORWING),
            ME.casts(names::REDIRECT),
            // Growth is the only spell Redirect can target, so no target is asked for.
            Resolve,
            ME.targets(BEARS),
            Resolve,
            Resolve,
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 2),
            ME.counters(MIRRORWING, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Mirrorwing gives no copy to a creature with protection from the spell")
        .interaction(&[names::LIGHTNING_BOLT, names::SILVER_KNIGHT])
        .battlefield(P0, &[MIRRORWING, BEARS])
        .battlefield(
            P1,
            &[
                names::SILVER_KNIGHT,
                BEARS,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P1, &[names::LIGHTNING_BOLT, names::LIGHTNING_BOLT])
        .actions(&[
            THEM.casts(names::LIGHTNING_BOLT),
            THEM.targets(MIRRORWING),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(names::SILVER_KNIGHT, 1),
            Resolve,
            ME.controls(MIRRORWING, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Mirrorwing copies a spell aimed at it only by a card spliced onto it")
        .interaction(&[names::SPIRITUAL_VISIT, names::GLACIAL_RAY])
        .battlefield(P0, &[MIRRORWING, BEARS])
        // The second instant keeps its owner asked for priority before each object resolves.
        .battlefield(
            P1,
            &[
                BEARS,
                names::PLAINS,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(
            P1,
            &[
                names::SPIRITUAL_VISIT,
                names::GLACIAL_RAY,
                props::INSTANT.card,
            ],
        )
        .actions(&[
            THEM.casts(names::SPIRITUAL_VISIT),
            THEM.picks_up_to(names::GLACIAL_RAY),
            THEM.targets(MIRRORWING),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls("Spirit Token", 1),
            Resolve,
            THEM.controls("Spirit Token", 2),
            ME.controls(MIRRORWING, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Mirrorwing does not trigger on a spell that targets another creature too")
        .interaction(&[names::SEEDS_OF_STRENGTH])
        .battlefield(P0, &[MIRRORWING, BEARS, names::FOREST, names::PLAINS])
        .hand(P0, &[names::SEEDS_OF_STRENGTH])
        .actions(&[
            ME.casts(names::SEEDS_OF_STRENGTH),
            ME.targets(MIRRORWING),
            ME.targets(MIRRORWING),
            ME.targets(BEARS),
            stack(1),
            Resolve,
            ME.pt(MIRRORWING, 6, 7),
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("Mirrorwing does not trigger on a spell that targets only another creature")
        .interaction(&[GROWTH])
        .battlefield(P0, &[MIRRORWING, BEARS, WOLF, names::FOREST])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            stack(1),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.counters(WOLF, CounterKind::PlusOne, 0),
            ME.counters(MIRRORWING, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Mirrorwing makes no copy when its caster has no other legal creature")
        .interaction(&[names::LIGHTNING_BOLT, names::SILVER_KNIGHT])
        .battlefield(P0, &[MIRRORWING, BEARS])
        .battlefield(
            P1,
            &[names::SILVER_KNIGHT, names::MOUNTAIN, names::MOUNTAIN],
        )
        .hand(P1, &[names::LIGHTNING_BOLT, names::LIGHTNING_BOLT])
        .actions(&[
            THEM.casts(names::LIGHTNING_BOLT),
            THEM.targets(MIRRORWING),
            stack(2),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(MIRRORWING, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Mirrorwing's copy of Seeds of Strength aims all three targets at one creature")
        .interaction(&[names::SEEDS_OF_STRENGTH])
        .battlefield(P0, &[MIRRORWING, BEARS, names::FOREST, names::PLAINS])
        .hand(P0, &[names::SEEDS_OF_STRENGTH])
        .actions(&[
            ME.casts(names::SEEDS_OF_STRENGTH),
            ME.targets(MIRRORWING),
            ME.targets(MIRRORWING),
            ME.targets(MIRRORWING),
            Resolve,
            stack(2),
            Resolve,
            ME.pt(BEARS, 5, 5),
            Resolve,
            ME.pt(MIRRORWING, 7, 8),
        ]),
    Scenario::new("Mirrorwing copies a spell that was countered before its ability resolves")
        .interaction(&[GROWTH])
        .battlefield(
            P0,
            &[
                MIRRORWING,
                BEARS,
                names::FOREST,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[GROWTH, names::COUNTERSPELL])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(MIRRORWING),
            ME.casts(names::COUNTERSPELL),
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.counters(MIRRORWING, CounterKind::PlusOne, 0),
        ]),
];

/// "Exile all other spells and counter all abilities": Abrupt Decay can't be countered and is
/// exiled, Twincast's copy of it goes too, Young Pyromancer's trigger and Prodigal Sorcerer's
/// ability are countered, and Stonebinder's Familiar triggers on the exile afterwards.
pub const CLEARS_THE_STACK: &[Scenario] = &[Scenario::new(
    "Summary Dismissal exiles an uncounterable spell and its copy and counters both abilities",
)
.interaction(&[
    names::ABRUPT_DECAY,
    names::TWINCAST,
    names::YOUNG_PYROMANCER,
    names::PRODIGAL_SORCERER,
    names::STONEBINDERS_FAMILIAR,
])
.battlefield(
    P0,
    &[
        names::YOUNG_PYROMANCER,
        names::PRODIGAL_SORCERER,
        names::STONEBINDERS_FAMILIAR,
        names::SWAMP,
        names::FOREST,
        names::ISLAND,
        names::ISLAND,
    ],
)
.hand(P0, &[names::ABRUPT_DECAY, names::TWINCAST])
.battlefield(
    P1,
    &[
        BEARS,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
    ],
)
.hand(P1, &[names::SUMMARY_DISMISSAL])
.actions(&[
    ME.casts(names::ABRUPT_DECAY),
    ME.targets(BEARS),
    Resolve,
    ME.casts(names::TWINCAST),
    Resolve,
    Resolve,
    ME.targets(BEARS),
    ME.activates(names::PRODIGAL_SORCERER, 0),
    ME.targets_player(THEM),
    THEM.casts(names::SUMMARY_DISMISSAL),
    Resolve,
    ME.counters(names::STONEBINDERS_FAMILIAR, CounterKind::PlusOne, 1),
    ME.has(Zone::Exile, names::ABRUPT_DECAY, 1),
    THEM.controls(BEARS, 1),
    THEM.life(20),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::NECRODUALITY, COPIES_WHAT_LEFT),
    (MIRRORWING, COPIES_FOR_THE_CASTER),
    (names::SUMMARY_DISMISSAL, CLEARS_THE_STACK),
    (names::SYNDIC_OF_TITHES, EXTORT),
    (names::POWDER_GANGER, SQUAD),
    (names::RUTHLESS_RADRAT, NONMANA_SQUAD),
    (names::GHASTLY_DISCOVERY, CONSPIRE),
    (names::EXCAVATION_TECHNIQUE, DEMONSTRATE),
    (names::CHAMELEON_MASTER_OF_DISGUISE, COPY_NAME),
    (names::SUPERIOR_SPIDER_MAN, COPY_FROM_GRAVEYARD),
    (names::PETER_PARKERS_CAMERA, COPY_ABILITY),
    (GOGO, COPY_ABILITY_TIMES),
];
