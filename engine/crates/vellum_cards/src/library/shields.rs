//! What saves a creature or keeps a source off it, and a limit on untapping: umbra armor
//! ([CR 702.89a]), exalted counters ([CR 122.1b]), protection from spells and from permanents that
//! were cast this turn ([CR 702.16a]), and "can't untap more than one" ([CR 502.3]).
//!
//! [CR 702.89a]: https://yawgatog.com/resources/magic-rules/#R70289a
//! [CR 122.1b]: https://yawgatog.com/resources/magic-rules/#R1221b
//! [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
//! [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023

use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const DOG: &str = names::DOG_UMBRA;
const LION: &str = names::LION_UMBRA;
const EMISSARY: &str = names::EMISSARY_OF_SOULFIRE;
const EMRAKUL: &str = names::EMRAKUL_THE_WORLD_ANEW;
const MOON: &str = names::WINTER_MOON;
const HAYTHAM: &str = names::HAYTHAM_KENWAY;
const SHAY: &str = names::SHAY_CORMAC;
const WHITE_KNIGHT: &str = names::WHITE_KNIGHT;
const ROYAL_ASSASSIN: &str = names::ROYAL_ASSASSIN;
const PATCHWORK: &str = names::PATCHWORK_AUTOMATON;

const GROUND: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
/// A flier with flash that enters with a shield counter.
const SHIELDED: &str = props::SHIELDED.card;
const REGENERATION: &str = props::REGENERATION.card;
const DUAL: &str = props::NONBASIC_LAND.card;

const WRATH: &str = names::WRATH_OF_GOD;
const CLEANSING: &str = names::PLANAR_CLEANSING;
const MURDER: &str = names::MURDER;
const BOLT: &str = names::LIGHTNING_BOLT;
const KAVU: &str = names::FLAMETONGUE_KAVU;
const WITNESS: &str = names::WITNESS_PROTECTION;
const PRODIGAL: &str = names::PRODIGAL_SORCERER;
const GROWTH: &str = names::GIANT_GROWTH;
const CONTORTION: &str = names::SPATIAL_CONTORTION;
const REANIMATE: &str = names::REANIMATE;
const ADEPT: &str = names::AETHER_ADEPT;
const RUMMAGER: &str = names::RUMMAGING_GOBLIN;
const MYR: &str = names::PERILOUS_MYR;
const TOMB: &str = names::ANCIENT_TOMB;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;

/// "If enchanted permanent would be destroyed, instead remove all damage marked on it and destroy
/// this Aura." The replacement is no regeneration, works for effects and for lethal damage, and
/// is one of several from which the creature's controller chooses (see CR 616.1).
pub const UMBRA_ARMOR: &[Scenario] = &[
    Scenario::new("Umbra armor saves a creature that can't be regenerated, and nothing taps")
        .interaction(&[WRATH])
        .hand(P0, &[DOG, WRATH])
        .battlefield(
            P0,
            &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, GROUND],
        )
        .battlefield(P1, &[FLIER])
        .actions(&[
            ME.casts(DOG),
            ME.targets(GROUND),
            Resolve,
            ME.casts(WRATH),
            Resolve,
            ME.controls(GROUND, 1),
            ME.tapped(GROUND, 0),
            ME.has(Zone::Graveyard, DOG, 1),
            THEM.has(Zone::Graveyard, FLIER, 1),
        ]),
    Scenario::new("An effect that destroys a creature and its umbra destroys the umbra alone")
        .interaction(&[CLEANSING])
        .hand(P0, &[DOG, CLEANSING])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, GROUND,
            ],
        )
        .actions(&[
            ME.casts(DOG),
            Resolve,
            ME.casts(CLEANSING),
            Resolve,
            ME.controls(GROUND, 1),
            ME.controls(DOG, 0),
            ME.has(Zone::Graveyard, DOG, 1),
        ]),
    Scenario::new("Umbra armor replaces lethal damage, and works once")
        .interaction(&[BOLT])
        .hand(P0, &[DOG, BOLT, BOLT])
        .battlefield(P0, &[PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, GROUND])
        .battlefield(P1, &[FLIER])
        .actions(&[
            ME.casts(DOG),
            ME.targets(GROUND),
            Resolve,
            ME.casts(BOLT),
            ME.targets(GROUND),
            Resolve,
            ME.controls(GROUND, 1),
            ME.has(Zone::Graveyard, DOG, 1),
            ME.casts(BOLT),
            ME.targets(GROUND),
            Resolve,
            ME.controls(GROUND, 0),
        ]),
    Scenario::new("An umbra on another player's creature bans it from combat and saves nothing")
        .interaction(&[BOLT])
        .hand(P0, &[DOG, BOLT])
        .battlefield(P0, &[PLAINS, PLAINS, MOUNTAIN, GROUND])
        .battlefield(P1, &[FLIER, GROUND])
        .actions(&[
            ME.casts(DOG),
            ME.targets(FLIER),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.passes(),
            // The other creature and no block.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.casts(BOLT),
            ME.targets(FLIER),
            Resolve,
            THEM.controls(FLIER, 0),
            ME.has(Zone::Graveyard, DOG, 1),
        ]),
    Scenario::new("An umbra on another player's creature keeps it from attacking")
        .hand(P0, &[DOG])
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[FLIER, GROUND])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(DOG),
            ME.targets(FLIER),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // The other creature and no attack.
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.done_attacking(),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
    Scenario::new(
        "One of two umbras is destroyed in place of a creature, as its controller chooses",
    )
    .interaction(&[LION, MURDER])
    .hand(P0, &[DOG, LION])
    .hand(P1, &[MURDER])
    .battlefield(P0, &[PLAINS, PLAINS, FOREST, FOREST, GROUND])
    .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
    .actions(&[
        ME.casts(DOG),
        Resolve,
        ME.casts(LION),
        Resolve,
        ME.pt(GROUND, 5, 4),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        THEM.casts(MURDER),
        Resolve,
        ME.deciding(DecisionKind::ChooseObject, 2),
        ME.picks(DOG),
        ME.has(Zone::Graveyard, DOG, 1),
        ME.controls(LION, 1),
        ME.pt(GROUND, 5, 4),
    ]),
    Scenario::new("A creature with umbra armor and a regeneration shield may regenerate instead")
        .interaction(&[MURDER])
        .hand(P0, &[DOG, REGENERATION, MURDER])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP, GROUND])
        .actions(&[
            ME.casts(DOG),
            Resolve,
            ME.casts(REGENERATION),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            ME.answers(DecisionKind::ChooseObject, Pick::Done),
            ME.tapped(GROUND, 1),
            ME.controls(DOG, 1),
        ]),
    Scenario::new("A creature with umbra armor and a shield counter may lose the counter instead")
        .interaction(&[MURDER])
        .hand(P0, &[DOG, MURDER])
        .battlefield(P0, &[PLAINS, PLAINS, SWAMP, SWAMP, SWAMP])
        .permanents(
            P0,
            &[Permanent::new(SHIELDED).counters(CounterKind::Shield, 1)],
        )
        .actions(&[
            ME.casts(DOG),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(SHIELDED),
            ME.counters(SHIELDED, CounterKind::Shield, 0),
            ME.controls(DOG, 1),
        ]),
];

/// Lethal damage asks the same choice of the creature's controller before any state-based action
/// is performed (see CR 704.5g).
pub const LETHAL_DAMAGE: &[Scenario] =
    &[
        Scenario::new(
            "One of two umbras is destroyed for lethal damage, as the controller chooses",
        )
        .interaction(&[DOG, KAVU])
        .hand(P0, &[DOG, LION, KAVU])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, FOREST, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, GROUND,
            ],
        )
        .actions(&[
            ME.casts(DOG),
            Resolve,
            ME.casts(LION),
            Resolve,
            ME.casts(KAVU),
            Resolve,
            ME.targets(GROUND),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(LION),
            ME.has(Zone::Graveyard, LION, 1),
            ME.controls(DOG, 1),
            ME.pt(GROUND, 2, 1),
        ]),
    ];

/// A keyword counter "causes that object to gain that keyword", and each instance of exalted
/// triggers on its own.
pub const EXALTED_COUNTERS: &[Scenario] = &[
    Scenario::new("Three exalted counters on one creature trigger three times")
        .hand(P0, &[EMISSARY, EMISSARY])
        .battlefield(
            P0,
            &[PLAINS, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND, GROUND],
        )
        .actions(&[
            ME.casts(EMISSARY),
            Resolve,
            Resolve,
            ME.casts(EMISSARY),
            Resolve,
            Resolve,
            ME.player_counters(CounterKind::Energy, 6),
            ME.activates(EMISSARY, 1),
            ME.targets(GROUND),
            Resolve,
            ME.activates(EMISSARY, 1),
            ME.targets(GROUND),
            Resolve,
            ME.activates(EMISSARY, 1),
            ME.targets(GROUND),
            Resolve,
            ME.counters(GROUND, CounterKind::Exalted, 3),
            ME.player_counters(CounterKind::Energy, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.pt(GROUND, 5, 4),
        ]),
    Scenario::new("A creature that lost its abilities has no exalted from its counter")
        .interaction(&[WITNESS])
        .hand(P0, &[EMISSARY, WITNESS])
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND, ISLAND, GROUND, FLIER])
        .actions(&[
            ME.casts(EMISSARY),
            Resolve,
            Resolve,
            ME.activates(EMISSARY, 1),
            ME.targets(FLIER),
            Resolve,
            ME.casts(WITNESS),
            ME.targets(FLIER),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
];

/// "Protection from spells and from permanents that were cast this turn": any spell, its
/// controller's own and colorless ones among them, and no ability of another permanent.
pub const FROM_WHAT_WAS_CAST: &[Scenario] = &[
    Scenario::new("Emrakul's cast takes a player's creatures, and they stay after it resolves")
        .hand(P0, &[EMRAKUL])
        .battlefield(P0, &[PLAINS; 12])
        .battlefield(P1, &[FLIER, GROUND, PLAINS])
        .actions(&[
            ME.casts(EMRAKUL),
            ME.targets_player(THEM),
            Resolve,
            ME.controls(FLIER, 1),
            ME.controls(GROUND, 1),
            THEM.controls(PLAINS, 1),
            stack(1),
            Resolve,
            ME.controls(EMRAKUL, 1),
        ]),
    Scenario::new("Emrakul leaving for a hand sacrifices its controller's creatures")
        .interaction(&[REANIMATE, ADEPT])
        .hand(P0, &[REANIMATE])
        .graveyard(P0, &[ADEPT])
        .battlefield(P0, &[SWAMP, FLIER])
        .battlefield(P1, &[EMRAKUL, GROUND, PLAINS])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            ME.targets(EMRAKUL),
            Resolve,
            THEM.has(Zone::Hand, EMRAKUL, 1),
            Resolve,
            THEM.controls(GROUND, 0),
            THEM.controls(PLAINS, 1),
            ME.controls(FLIER, 1),
            ME.controls(ADEPT, 1),
        ]),
    Scenario::new("Emrakul discarded is cast for its madness cost of six {C}")
        .interaction(&[RUMMAGER, TOMB])
        .hand(P0, &[EMRAKUL])
        .library(P0, &[PLAINS, PLAINS])
        .battlefield(P0, &[RUMMAGER, TOMB, TOMB, TOMB])
        .battlefield(P1, &[GROUND])
        .actions(&[
            ME.activates(RUMMAGER, 0),
            Resolve,
            ME.yes(),
            ME.targets_player(THEM),
            Resolve,
            ME.controls(GROUND, 1),
            Resolve,
            ME.controls(EMRAKUL, 1),
        ]),
    Scenario::new("A creature's own controller can't target it through protection from spells")
        .interaction(&[GROWTH])
        .hand(P0, &[GROWTH])
        .battlefield(P0, &[EMRAKUL, GROUND, FOREST])
        .actions(&[
            ME.casts(GROWTH),
            // The other creature is the only target.
            Resolve,
            ME.pt(GROUND, 5, 4),
            ME.pt(EMRAKUL, 12, 12),
        ]),
    Scenario::new("Protection from spells stops a colorless spell")
        .interaction(&[CONTORTION, TOMB])
        .hand(P0, &[CONTORTION])
        .battlefield(P0, &[TOMB])
        .battlefield(P1, &[EMRAKUL, GROUND])
        .actions(&[
            ME.casts(CONTORTION),
            Resolve,
            THEM.pt(EMRAKUL, 12, 12),
            THEM.controls(GROUND, 0),
        ]),
    Scenario::new("Protection from spells doesn't stop the ability of a permanent")
        .interaction(&[PRODIGAL])
        .battlefield(P0, &[PRODIGAL])
        .battlefield(P1, &[EMRAKUL])
        .actions(&[
            ME.activates(PRODIGAL, 0),
            ME.targets(EMRAKUL),
            Resolve,
            THEM.controls(EMRAKUL, 1),
        ]),
    Scenario::new("The ability of a creature that was cast this turn can't target")
        .interaction(&[KAVU])
        .hand(P0, &[KAVU])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[EMRAKUL])
        .actions(&[
            ME.casts(KAVU),
            Resolve,
            // The Kavu is the only creature that its own ability can target.
            Resolve,
            ME.controls(KAVU, 0),
            THEM.controls(EMRAKUL, 1),
        ]),
    Scenario::new("The ability of a creature that was put onto the battlefield can target")
        .interaction(&[KAVU, REANIMATE])
        .hand(P0, &[REANIMATE])
        .graveyard(P0, &[KAVU])
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[EMRAKUL])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(EMRAKUL),
            Resolve,
            ME.controls(KAVU, 1),
            THEM.controls(EMRAKUL, 1),
        ]),
    Scenario::new("The ability of a creature that was cast this turn and died can't target")
        .interaction(&[BOLT, MYR])
        .hand(P0, &[MYR, BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[EMRAKUL, GROUND])
        .actions(&[
            ME.casts(MYR),
            Resolve,
            ME.casts(BOLT),
            ME.targets(MYR),
            Resolve,
            // The two players and the other creature.
            ME.deciding(DecisionKind::Target, 3),
            ME.targets(GROUND),
            Resolve,
            THEM.controls(GROUND, 0),
        ]),
    Scenario::new("A creature that was cast this turn can't block")
        .hand(P1, &[SHIELDED])
        .battlefield(P0, &[EMRAKUL])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS, FLIER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.casts(SHIELDED),
            ME.attacks_with(EMRAKUL),
            // The creature that was there already, and no block.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(8),
        ]),
];

/// The tapped lands of a player in whose untap step one nonbasic land untaps.
const TAPPED_LANDS: &[Permanent] = &[
    Permanent::new(DUAL).tapped(),
    Permanent::new(TOMB).tapped(),
    Permanent::new(PLAINS).tapped(),
    Permanent::new(PLAINS).tapped(),
];

/// "Players can't untap more than one nonbasic land during their untap steps."
pub const UNTAP_LIMIT: &[Scenario] = &[
    Scenario::new("The active player untaps one nonbasic land of their choice and every basic")
        .interaction(&[TOMB])
        .at(2, P1, TurnStep::PostcombatMain)
        .battlefield(P0, &[MOON])
        .permanents(P0, TAPPED_LANDS)
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            advance_to(2, TurnStep::End),
            THEM.passes(),
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(TOMB),
            advance_to(3, TurnStep::PrecombatMain),
            ME.tapped(DUAL, 1),
            ME.tapped(TOMB, 0),
            ME.tapped(PLAINS, 0),
        ]),
    Scenario::new("Two limits on another player's lands still let one untap")
        .interaction(&[TOMB])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[MOON, MOON])
        .permanents(P1, TAPPED_LANDS)
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::End),
            ME.passes(),
            THEM.picks_up_to(DUAL),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.tapped(DUAL, 0),
            THEM.tapped(TOMB, 1),
            THEM.tapped(PLAINS, 0),
        ]),
    Scenario::new("Of two alike nonbasic lands one untaps with no question")
        .at(2, P1, TurnStep::PostcombatMain)
        .battlefield(P0, &[MOON])
        .permanents(
            P0,
            &[Permanent::new(DUAL).tapped(), Permanent::new(DUAL).tapped()],
        )
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[advance_to(3, TurnStep::PrecombatMain), ME.tapped(DUAL, 1)]),
];

/// "Other Knights you control get +2/+2 and have protection from Assassins." (CR 702.16f).
pub const HAYTHAM_PROTECTION: &[Scenario] =
    &[
        Scenario::new("Other Knights have protection from Assassins and cannot be blocked by one")
            .interaction(&[WHITE_KNIGHT, ROYAL_ASSASSIN])
            .battlefield(P0, &[HAYTHAM, WHITE_KNIGHT])
            .battlefield(P1, &[ROYAL_ASSASSIN])
            .actions(&[
                ME.attacks_with(WHITE_KNIGHT),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
            ]),
    ];

/// "Permanents your opponents control lose hexproof, indestructible, protection, shroud, and ward
/// until end of turn." (CR 613.1f).
pub const SHAY_LOSS: &[Scenario] = &[Scenario::new(
    "Losing protection and ward lets black removal and a bolt resolve without paying ward",
)
.interaction(&[WHITE_KNIGHT, PATCHWORK, MURDER, BOLT])
.hand(P0, &[MURDER, BOLT])
.battlefield(P0, &[SHAY, SWAMP, SWAMP, SWAMP, PLAINS, MOUNTAIN])
.battlefield(P1, &[WHITE_KNIGHT, PATCHWORK])
.actions(&[
    ME.activates(SHAY, 0),
    Resolve,
    ME.casts(MURDER),
    ME.targets(WHITE_KNIGHT),
    Resolve, // Shay's bounty counter trigger
    Resolve, // Murder destroys White Knight
    Resolve, // Shay's dies trigger (+2/+2 counters)
    THEM.has(Zone::Graveyard, WHITE_KNIGHT, 1),
    ME.casts(BOLT),
    ME.targets(PATCHWORK),
    Resolve, // Shay's bounty counter trigger
    Resolve, // Bolt destroys Patchwork Automaton (no ward trigger)
    Resolve, // Shay's dies trigger (+2/+2 counters)
    THEM.has(Zone::Graveyard, PATCHWORK, 1),
    ME.counters(SHAY, CounterKind::PlusOne, 4),
])];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DOG, UMBRA_ARMOR),
    (LION, LETHAL_DAMAGE),
    (EMISSARY, EXALTED_COUNTERS),
    (EMRAKUL, FROM_WHAT_WAS_CAST),
    (MOON, UNTAP_LIMIT),
    (HAYTHAM, HAYTHAM_PROTECTION),
    (SHAY, SHAY_LOSS),
];
