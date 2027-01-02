//! How many times a creature has mutated ([`vellum_card::Amount::TimesMutated`]), cards exiled until
//! a number of them match ([`vellum_card::ExileMatch::Cards`]), lethal damage by power
//! ([`vellum_card::PermanentRule::LethalDamageByPower`]), and how often a player cycled a card with
//! one name ([`vellum_card::Condition::CycledThisNameAtLeast`]).

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const PORCUPARROT: &str = names::PORCUPARROT;
const HEMOPHAGE: &str = names::INSATIABLE_HEMOPHAGE;
const LIGER: &str = names::HUNTMASTER_LIGER;
const ARCHIPELAGORE: &str = names::ARCHIPELAGORE;
const STARRIX: &str = names::AUSPICIOUS_STARRIX;
const YIDARO: &str = names::YIDARO_WANDERING_MONSTER;
const ZILORTHA: &str = names::ZILORTHA_STRENGTH_INCARNATE;
const CLOUDPIERCER: &str = names::CLOUDPIERCER;
const RHET_TOMB_MYSTIC: &str = names::RHET_TOMB_MYSTIC;

/// A 4/4 with reach and trample and a mutate cost of {1}{G}{G}.
const MUTANT: &str = names::GEMRAZER;
/// A vanilla 2/2.
const BEARS: &str = names::GRIZZLY_BEARS;
/// A vanilla 3/3.
const GIANT: &str = names::HILL_GIANT;
/// A 0/2 with flying.
const ORNITHOPTER: &str = names::ORNITHOPTER;
/// A 0/8 with defender.
const WALL: &str = names::WALL_OF_STONE;
/// A vanilla 1/4.
const TURTLE: &str = names::HORNED_TURTLE;
/// A vanilla 2/1.
const VANGUARD: &str = names::ELITE_VANGUARD;
/// "Razor Rings deals 4 damage to target attacking or blocking creature. You gain life equal to the
/// excess damage dealt this way."
const RINGS: &str = names::RAZOR_RINGS;
const BOLT: &str = names::LIGHTNING_BOLT;
const SHOCK: &str = names::SHOCK;
/// "{T}: This creature deals 1 damage to any target."
const PINGER: &str = names::PRODIGAL_PYROMANCER;
/// "Destroy target creature."
const MURDER: &str = names::MURDER;
const COUNTER: &str = props::INSTANT.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// `card` cast for its mutate cost, its first option.
const fn mutate(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// "The number of times this creature has mutated" counts the spells that merged with it, over or
/// under, and none for a creature that has not mutated or a copy of one that has.
pub const PINGS_BY_MUTATIONS: &[Scenario] = &[
    Scenario::new("Porcuparrot that has mutated once deals 1 damage")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, BEARS])
        .hand(P0, &[PORCUPARROT])
        .library(P1, &[ISLAND])
        .actions(&[
            mutate(PORCUPARROT),
            Resolve,
            ME.yes(),
            ME.activates(PORCUPARROT, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
        ]),
    Scenario::new("Porcuparrot under a creature that mutates again deals 2 damage")
        .interaction(&[MUTANT])
        // Either land can pay generic mana, so there are Forests enough for both costs
        // whichever the first one taps.
        .battlefield(
            P0,
            &[MOUNTAIN, FOREST, FOREST, FOREST, FOREST, FOREST, BEARS],
        )
        .hand(P0, &[PORCUPARROT, MUTANT])
        .library(P1, &[ISLAND])
        .actions(&[
            mutate(PORCUPARROT),
            Resolve,
            ME.no(),
            mutate(MUTANT),
            Resolve,
            ME.no(),
            ME.activates_merged(BEARS, 0, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
        ]),
    Scenario::new("Porcuparrot that has not mutated deals no damage")
        .battlefield(P0, &[PORCUPARROT])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.activates(PORCUPARROT, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(20),
        ]),
    // CR 608.2h: "the effect uses the object's last known information."
    Scenario::new("Porcuparrot destroyed in response still deals 1 damage")
        .interaction(&[MURDER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, BEARS])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[PORCUPARROT])
        .hand(P1, &[MURDER])
        .library(P1, &[ISLAND])
        .actions(&[
            mutate(PORCUPARROT),
            Resolve,
            ME.yes(),
            ME.activates(PORCUPARROT, 0),
            ME.targets_player(THEM),
            THEM.casts(MURDER),
            ME.picks(BEARS),
            ME.controls(PORCUPARROT, 0),
            THEM.life(19),
        ]),
];

/// Each trigger reads the number as it resolves.
pub const DRAINS_BY_MUTATIONS: &[Scenario] = &[
    Scenario::new("Insatiable Hemophage drains 1 and then 2 as the creature mutates twice")
        .interaction(&[PORCUPARROT])
        .battlefield(
            P0,
            &[SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, BEARS],
        )
        .hand(P0, &[HEMOPHAGE, PORCUPARROT])
        .library(P1, &[ISLAND])
        .actions(&[
            mutate(HEMOPHAGE),
            Resolve,
            ME.yes(),
            Resolve,
            THEM.life(19),
            ME.life(21),
            mutate(PORCUPARROT),
            Resolve,
            ME.no(),
            Resolve,
            THEM.life(17),
            ME.life(23),
        ]),
    // The new object has not mutated (CR 400.7), so nothing is left of the count.
    Scenario::new("Insatiable Hemophage cast for its mana cost has not mutated")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, BEARS])
        .hand(P0, &[HEMOPHAGE])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(HEMOPHAGE),
            Resolve,
            stack(0),
            ME.controls(HEMOPHAGE, 1),
            THEM.life(20),
        ]),
];

/// The merged creature itself is no other creature.
pub const PUMPS_BY_MUTATIONS: &[Scenario] =
    &[
        Scenario::new("Huntmaster Liger gives each other creature +1/+1, and not itself")
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS, BEARS])
            .permanents(P0, &[Permanent::new(VANGUARD)])
            .battlefield(P1, &[GIANT])
            .hand(P0, &[LIGER])
            .library(P1, &[ISLAND])
            .actions(&[
                mutate(LIGER),
                Resolve,
                ME.yes(),
                Resolve,
                ME.pt(LIGER, 3, 4),
                ME.pt(VANGUARD, 3, 2),
                THEM.pt(GIANT, 3, 3),
            ]),
    ];

/// The number of targets is settled as the ability goes on the stack.
pub const TAPS_BY_MUTATIONS: &[Scenario] =
    &[
        Scenario::new(
            "Archipelagore that has mutated once taps one creature through an untap step",
        )
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, BEARS])
        .battlefield(P1, &[GIANT, ORNITHOPTER])
        .hand(P0, &[ARCHIPELAGORE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            mutate(ARCHIPELAGORE),
            Resolve,
            ME.yes(),
            ME.target_count(1),
            ME.targets(GIANT),
            Resolve,
            THEM.tapped(GIANT, 1),
            THEM.tapped(ORNITHOPTER, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            THEM.tapped(GIANT, 1),
        ]),
    ];

/// "Exile cards from the top of your library until you exile X permanent cards."
pub const EXILES_UNTIL_COUNTED: &[Scenario] = &[
    // A card that is not a permanent card stays in exile (the card's ruling).
    Scenario::new("Auspicious Starrix puts the first permanent card onto the battlefield")
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, BEARS])
        .hand(P0, &[STARRIX])
        .library(P0, &[COUNTER, GIANT, ISLAND, ISLAND])
        .library(P1, &[ISLAND])
        .actions(&[
            mutate(STARRIX),
            Resolve,
            ME.yes(),
            Resolve,
            ME.controls(GIANT, 1),
            ME.controls(ISLAND, 0),
            ME.has(Zone::Exile, COUNTER, 1),
            ME.library_top(&[ISLAND, ISLAND]),
        ]),
    Scenario::new("Auspicious Starrix that has mutated twice exiles its short library whole")
        .interaction(&[PORCUPARROT, BOLT])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, BEARS,
            ],
        )
        .hand(P0, &[PORCUPARROT, STARRIX])
        .library(P0, &[COUNTER, GIANT, BOLT])
        .library(P1, &[ISLAND])
        .actions(&[
            mutate(PORCUPARROT),
            Resolve,
            ME.yes(),
            mutate(STARRIX),
            Resolve,
            ME.yes(),
            Resolve,
            ME.controls(GIANT, 1),
            ME.has(Zone::Exile, COUNTER, 1),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has_cards(Zone::Library, 0),
        ]),
];

/// Damage is compared with the power of creatures you control, wherever the rules ask what is
/// lethal (CR 704.5g, CR 702.19b, CR 120.10).
pub const LETHAL_BY_POWER: &[Scenario] = &[
    Scenario::new("Zilortha survives damage past its toughness and below its power")
        .interaction(&[BOLT])
        .battlefield(P0, &[ZILORTHA, MOUNTAIN])
        .hand(P0, &[BOLT, COUNTER])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(ZILORTHA),
            Resolve,
            ME.controls(ZILORTHA, 1),
        ]),
    // Zilortha's ruling: "A creature with 0 power isn't destroyed unless it has at least 1 damage
    // marked on it."
    Scenario::new("With Zilortha a creature with 0 power stays until it is dealt 1 damage")
        .interaction(&[PINGER])
        .battlefield(P0, &[ZILORTHA, ORNITHOPTER, WALL, PINGER])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.controls(ORNITHOPTER, 1),
            ME.activates(PINGER, 0),
            ME.targets(ORNITHOPTER),
            Resolve,
            ME.controls(ORNITHOPTER, 0),
            ME.controls(WALL, 1),
        ]),
    Scenario::new("Zilortha says nothing of an opponent's creature")
        .interaction(&[SHOCK])
        .battlefield(P0, &[ZILORTHA, MOUNTAIN])
        .battlefield(P1, &[ORNITHOPTER, WALL])
        .hand(P0, &[SHOCK])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(WALL),
            Resolve,
            THEM.controls(WALL, 1),
        ]),
    // Zilortha's ruling: "nonlethal damage dealt to a creature you control may become lethal if
    // Zilortha enters or leaves the battlefield during that turn."
    Scenario::new("Damage becomes lethal as Zilortha leaves the battlefield")
        .interaction(&[PINGER, MURDER])
        .battlefield(P0, &[ZILORTHA, VANGUARD, PINGER, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets(VANGUARD),
            Resolve,
            ME.controls(VANGUARD, 1),
            ME.casts(MURDER),
            ME.targets(ZILORTHA),
            Resolve,
            ME.controls(ZILORTHA, 0),
            ME.controls(VANGUARD, 0),
        ]),
    // CR 702.19b: the trampler assigns the blocker lethal damage, which is its power: 1, not 4.
    Scenario::new("A trampler assigns Zilortha's blocker its power and the rest to the player")
        .interaction(&[MUTANT])
        .battlefield(P0, &[MUTANT])
        .battlefield(P1, &[ZILORTHA, TURTLE])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MUTANT),
            THEM.chooses(DecisionKind::Blocker, TURTLE),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(17),
            THEM.controls(TURTLE, 0),
        ]),
    // CR 120.10: 4 damage is 2 past the Vanguard's power, and 3 past its toughness.
    Scenario::new("Excess damage to a creature beside Zilortha is counted past its power")
        .interaction(&[RINGS])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[RINGS])
        .battlefield(P1, &[ZILORTHA, VANGUARD])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(VANGUARD),
            THEM.done_attacking(),
            ME.casts(RINGS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, VANGUARD, 1),
            ME.life(22),
        ]),
];

/// The cycle that triggered the ability counts too, and so do other cards with the name, but not
/// an opponent's cycles.
pub const CYCLED_FOUR_TIMES: &[Scenario] =
    &[
        Scenario::new("Yidaro is shuffled into its library three times, and enters the fourth")
            .battlefield(P0, &[MOUNTAIN; 8])
            .hand(P0, &[YIDARO, YIDARO, YIDARO, YIDARO])
            .library(P0, &[ISLAND; 8])
            .library(P1, &[ISLAND])
            .actions(&[
                ME.activates(YIDARO, 0),
                Resolve,
                ME.has(Zone::Graveyard, YIDARO, 0),
                ME.has(Zone::Library, YIDARO, 1),
                Resolve,
                ME.activates(YIDARO, 0),
                Resolve,
                Resolve,
                ME.activates(YIDARO, 0),
                Resolve,
                ME.controls(YIDARO, 0),
                Resolve,
                ME.activates(YIDARO, 0),
                Resolve,
                ME.controls(YIDARO, 1),
                ME.has(Zone::Graveyard, YIDARO, 0),
            ]),
    ];

/// A creature card under a mutated permanent keeps its static abilities that reach other zones
/// ([CR 702.140e]): mutating Cloudpiercer on top of Rhet-Tomb Mystic still gives creature cards
/// in hand cycling {1}{U}.
///
/// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
pub const MUTATED_REACHING: &[Scenario] = &[Scenario::new(
    "Rhet-Tomb Mystic under a mutated creature still grants cycling to creatures in hand",
)
.interaction(&[CLOUDPIERCER])
.battlefield(
    P0,
    &[
        MOUNTAIN,
        ISLAND,
        ISLAND,
        ISLAND,
        ISLAND,
        ISLAND,
        RHET_TOMB_MYSTIC,
    ],
)
.hand(P0, &[CLOUDPIERCER, BEARS])
.library(P0, &[PLAINS])
.library(P1, &[ISLAND])
.actions(&[
    mutate(CLOUDPIERCER),
    Resolve,
    ME.yes(),
    // Decline Cloudpiercer's mutate trigger ("you may discard a card").
    Resolve,
    ME.no(),
    ME.activates_given(BEARS, 0),
    Resolve,
    ME.has(Zone::Graveyard, BEARS, 1),
    ME.has(Zone::Hand, PLAINS, 1),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (PORCUPARROT, PINGS_BY_MUTATIONS),
    (HEMOPHAGE, DRAINS_BY_MUTATIONS),
    (LIGER, PUMPS_BY_MUTATIONS),
    (ARCHIPELAGORE, TAPS_BY_MUTATIONS),
    (STARRIX, EXILES_UNTIL_COUNTED),
    (ZILORTHA, LETHAL_BY_POWER),
    (YIDARO, CYCLED_FOUR_TIMES),
    (RHET_TOMB_MYSTIC, MUTATED_REACHING),
];
