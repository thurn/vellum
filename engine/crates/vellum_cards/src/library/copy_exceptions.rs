//! Copy spells, counters and tokens with their exceptions: `Amount::TriggeringTargets`,
//! copying a discarded card's copiable values with exceptions and tapped arrival, delayed
//! single-use spell copies, second-spell conditional copy or draw, `StackEffect::CopyTargeting`
//! aimed at a newly created token, end-step token copy snapshots, and artifact-token
//! additional-token replacements, and a copy aimed at another opponent's permanent.

use vellum_card::{Colors, CounterKind, Subtype, TurnStep, Zone};
use vellum_engine::{DecisionKind, Seat};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const BIBLIOPHILE: &str = names::VORACIOUS_BIBLIOPHILE;
const HASHATON: &str = names::HASHATON_SCARABS_FIST;
const TRAINING_POST: &str = names::ADAPTIVE_TRAINING_POST;
const SHIKO: &str = names::SHIKO_AND_NARSET_UNIFIED;
const HEROISM: &str = names::FRONTLINE_HEROISM;
const SOLIDARITY: &str = names::RENEWED_SOLIDARITY;
const STRIDEHANGAR: &str = names::STRIDEHANGAR_AUTOMATON;
const SPARKS: &str = names::CHOREOGRAPHED_SPARKS;

const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const FORK: &str = names::FORK;
const GROWTH: &str = names::GIANT_GROWTH;
const SEEDS: &str = names::SEEDS_OF_STRENGTH;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const IMP: &str = names::PUTRID_IMP;
const CRYPT: &str = names::TORMODS_CRYPT;
const COUNTERPART: &str = names::CACKLING_COUNTERPART;
const PROCESSION: &str = names::ANOINTED_PROCESSION;
const LARVA: &str = names::WURMCOIL_LARVA;
const FRIENDSHIP: &str = names::FORBIDDEN_FRIENDSHIP;
const MAGMARCH: &str = names::EXTERMINATOR_MAGMARCH;
const RIPPLE: &str = names::REALITY_RIPPLE;
const SEAT_THREE: Player = Player(Seat::P2);

const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const SOLDIER: &str = "Soldier Token";
const THOPTER: &str = "Thopter Token";

const BIBLIOPHILE_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Voracious Bibliophile counts all targets of a spell even if that spell is countered",
    )
    .interaction(&[SEEDS])
    .battlefield(P0, &[BIBLIOPHILE, BEARS, FOREST, PLAINS])
    .hand(P0, &[SEEDS])
    .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
    .battlefield(P1, &[ISLAND, ISLAND])
    .hand(P1, &[COUNTERSPELL])
    .actions(&[
        ME.casts(SEEDS),
        ME.targets(BEARS),
        ME.targets(BEARS),
        ME.targets(BEARS),
        stack(2),
        THEM.casts(COUNTERSPELL),
        Resolve,
        ME.has(Zone::Hand, ISLAND, 3),
    ]),
    Scenario::new("Voracious Bibliophile does not trigger on a spell with no targets")
        .battlefield(P0, &[BIBLIOPHILE, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(BEARS),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 0),
        ]),
];

const HASHATON_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Hashaton copies a discarded creature card as a tapped 4/4 black Zombie even if exiled",
    )
    .interaction(&[IMP, CRYPT])
    .battlefield(P0, &[HASHATON, IMP, ISLAND, ISLAND, ISLAND])
    .hand(P0, &[BEARS])
    .battlefield(P1, &[CRYPT])
    .actions(&[
        ME.activates(IMP, 0),
        // Imp ability + Hashaton trigger on stack; opponent exiles P0's graveyard first.
        THEM.activates(CRYPT, 0),
        THEM.targets_player(ME),
        Resolve,
        // Hashaton's trigger resolves even though Grizzly Bears left the graveyard.
        Resolve,
        ME.answers(DecisionKind::YesNo, Pick::Yes),
        ME.controls(BEARS, 1),
        ME.tapped(BEARS, 1),
        ME.token_pt(BEARS, 4, 4),
        ME.colored(Zone::Battlefield, BEARS, Colors::BLACK),
        ME.has_subtype(BEARS, Subtype::Zombie, true),
        ME.has_subtype(BEARS, Subtype::Bear, false),
    ]),
    Scenario::new("Hashaton does not trigger when a noncreature card is discarded")
        .interaction(&[IMP])
        .battlefield(P0, &[HASHATON, IMP, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[ISLAND])
        .actions(&[
            ME.activates(IMP, 0),
            // Only Putrid Imp's ability is on the stack.
            stack(1),
            Resolve,
        ]),
];

const TRAINING_POST_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Adaptive Training Post gains up to three charge counters and copies only the next spell",
)
.interaction(&[BOLT])
.battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
.permanents(
    P0,
    &[Permanent::new(TRAINING_POST).counters(CounterKind::Charge, 2)],
)
.hand(P0, &[BOLT, BOLT, BOLT])
.actions(&[
    ME.casts(BOLT),
    ME.targets_player(THEM),
    Resolve,
    ME.counters(TRAINING_POST, CounterKind::Charge, 3),
    Resolve,
    THEM.life(17),
    // Remove three charge counters to set up the delayed copy trigger.
    ME.activates(TRAINING_POST, 1),
    Resolve,
    ME.counters(TRAINING_POST, CounterKind::Charge, 0),
    // Next instant or sorcery is copied once (and also puts 1 charge counter back).
    ME.casts(BOLT),
    ME.targets_player(THEM),
    ME.answers(
        DecisionKind::TriggerOrder,
        Pick::Trigger {
            card: TRAINING_POST,
            ability: 0,
        },
    ),
    // Ability 2 (delayed copy) is on top, then Bolt copy, then ability 0 (charge counter), then Bolt.
    Resolve,
    ME.targets_player(THEM),
    Resolve,
    Resolve,
    Resolve,
    THEM.life(11),
    // Second instant this turn is NOT copied because the delayed trigger was consumed.
    ME.casts(BOLT),
    ME.targets_player(THEM),
    Resolve,
    Resolve,
    THEM.life(8),
])];

const SHIKO_SCENARIOS: &[Scenario] = &[
    Scenario::new("Shiko and Narset copies a second spell that targets a player")
        .interaction(&[BOLT])
        .battlefield(P0, &[SHIKO, FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[BEARS, BOLT])
        .library(P0, &[ISLAND])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
            ME.has(Zone::Hand, ISLAND, 0),
        ]),
    Scenario::new("Shiko and Narset draws a card when the second spell has no targets")
        .interaction(&[BOLT])
        .battlefield(P0, &[SHIKO, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[BOLT, BEARS])
        .library(P0, &[ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

const HEROISM_SCENARIOS: &[Scenario] = &[
    Scenario::new("Frontline Heroism creates a Soldier and aims the spell copy at it")
        .interaction(&[GROWTH])
        .battlefield(P0, &[HEROISM, BEARS, FOREST])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            Resolve,
            Resolve,
            Resolve,
            ME.pt(BEARS, 5, 5),
            ME.controls(SOLDIER, 1),
            ME.token_pt(SOLDIER, 4, 4),
        ]),
    Scenario::new("Frontline Heroism does not trigger on a spell targeting an opponent's creature")
        .interaction(&[GROWTH])
        .battlefield(P0, &[HEROISM, FOREST])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[GROWTH])
        .actions(&[ME.casts(GROWTH), stack(1), Resolve, ME.controls(SOLDIER, 0)]),
];

const SOLIDARITY_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Renewed Solidarity snapshots matching tokens that entered this turn including copies of copies",
    )
    .interaction(&[COUNTERPART])
    .battlefield(
        P0,
        &[
            PLAINS, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
        ],
    )
    .permanents(P0, &[Permanent::new(BEARS).tapped()])
    .hand(P0, &[SOLIDARITY, COUNTERPART, COUNTERPART])
    .actions(&[
        ME.casts(SOLIDARITY),
        Resolve,
        ME.chooses_named("Bear"),
        // Create Bear token #1 (copy of Grizzly Bears — sole creature, auto-targeted).
        ME.casts(COUNTERPART),
        Resolve,
        // Create Bear token #2 (copy of Grizzly Bears token — copy of a copy).
        ME.casts(COUNTERPART),
        ME.targets(BEARS),
        Resolve,
        ME.controls(BEARS, 3),
        advance_to(1, TurnStep::End),
        Resolve,
        // 1 nontoken + 2 tokens entered this turn + 2 copies created at end step = 5.
        ME.controls(BEARS, 5),
        // Bears get +1/+0 from Renewed Solidarity.
        ME.pt(BEARS, 3, 2),
    ]),
];

const STRIDEHANGAR_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Stridehangar Automaton adds one Thopter once per artifact token event with two replacements",
    )
    .interaction(&[LARVA, PROCESSION, BOLT])
    .battlefield(P0, &[STRIDEHANGAR, PROCESSION, LARVA, MOUNTAIN])
    .hand(P0, &[BOLT])
    .actions(&[
        ME.casts(BOLT),
        ME.targets(LARVA),
        Resolve,
        // Wurmcoil Larva's death trigger creates two different artifact Wurm tokens at once.
        Resolve,
        // Apply Stridehangar first (+1 Thopter), then Anointed Procession doubles all tokens.
        ME.picks(STRIDEHANGAR),
        ME.controls(THOPTER, 2),
        // Thopters get +1/+1 from Stridehangar Automaton.
        ME.token_pt(THOPTER, 2, 2),
    ]),
    Scenario::new("Stridehangar Automaton adds no Thopter when no artifact token is created")
        .interaction(&[FRIENDSHIP])
        .battlefield(P0, &[STRIDEHANGAR, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FRIENDSHIP])
        .actions(&[ME.casts(FRIENDSHIP), Resolve, ME.controls(THOPTER, 0)]),
];

const fn mode(index: u8) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

const CHOREOGRAPHED_SPARKS_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Choreographed Sparks creature mode gives the resolved token haste and end-step sacrifice",
    )
    .battlefield(P0, &[FOREST, FOREST, MOUNTAIN, MOUNTAIN])
    .hand(P0, &[BEARS, SPARKS])
    .actions(&[
        ME.casts(BEARS),
        ME.casts(SPARKS),
        Resolve,
        Resolve,
        Resolve,
        ME.controls(BEARS, 2),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEARS),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.life(18),
        advance_to(1, TurnStep::End),
        Resolve,
        ME.controls(BEARS, 1),
    ]),
    Scenario::new(
        "Choreographed Sparks both modes retargets the instant copy and gives the creature token haste and end-step sacrifice",
    )
    .interaction(&[BOLT])
    .battlefield(P0, &[FOREST, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .battlefield(P1, &[BEARS])
    .hand(P0, &[BEARS, BOLT, SPARKS])
    .actions(&[
        ME.casts(BEARS),
        ME.casts(BOLT),
        ME.targets_player(THEM),
        ME.casts(SPARKS),
        mode(0),
        mode(1),
        Resolve,
        ME.targets(BEARS),
        Resolve,
        Resolve,
        THEM.controls(BEARS, 0),
        Resolve,
        THEM.life(17),
        Resolve,
        ME.controls(BEARS, 2),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEARS),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.life(15),
        advance_to(1, TurnStep::End),
        Resolve,
        ME.controls(BEARS, 1),
    ]),
    Scenario::new(
        "Choreographed Sparks countered creature spell copy enters no token and leaves no end-step trigger",
    )
    .battlefield(P0, &[FOREST, FOREST, MOUNTAIN, MOUNTAIN])
    .hand(P0, &[BEARS, SPARKS])
    .battlefield(P1, &[ISLAND; 4])
    .hand(P1, &[COUNTERSPELL, COUNTERSPELL])
    .actions(&[
        ME.casts(BEARS),
        ME.casts(SPARKS),
        Resolve,
        ME.passes(),
        THEM.casts(COUNTERSPELL),
        THEM.targets(BEARS),
        Resolve,
        ME.passes(),
        THEM.casts(COUNTERSPELL),
        ME.controls(BEARS, 0),
        ME.has(Zone::Graveyard, BEARS, 1),
        advance_to(1, TurnStep::End),
        stack(0),
        ME.controls(BEARS, 0),
    ]),
    Scenario::new(
        "Choreographed Sparks can be targeted by Fork but cannot be copied",
    )
    .interaction(&[BOLT, FORK])
    .battlefield(P0, &[MOUNTAIN; 5])
    .hand(P0, &[BOLT, SPARKS, FORK])
    .actions(&[
        ME.casts(BOLT),
        ME.targets_player(THEM),
        ME.casts(SPARKS),
        ME.casts(FORK),
        ME.targets(SPARKS),
        Resolve,
        stack(2),
        Resolve,
        ME.targets_player(THEM),
        Resolve,
        Resolve,
        THEM.life(14),
    ]),
];

const MAGMARCH_SCENARIOS: &[Scenario] = &[
    // One target chosen three times is still "only a single nonland permanent", and the copy
    // targets the other opponent's permanent with all three.
    Scenario::new("Exterminator Magmarch copies a repeated target onto the other opponent")
        .interaction(&[SEEDS])
        .seats(3)
        .battlefield(P0, &[MAGMARCH, FOREST, PLAINS])
        .hand(P0, &[SEEDS])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[BEARS])
        .actions(&[
            ME.casts(SEEDS),
            ME.targets(BEARS),
            ME.targets(BEARS),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            SEAT_THREE.pt(BEARS, 5, 5),
            THEM.pt(BEARS, 2, 2),
            Resolve,
            THEM.pt(BEARS, 5, 5),
        ]),
    // The targeted creature dies in response: its controller is still the opponent who is not
    // "another", so their other creature is not offered.
    Scenario::new("Exterminator Magmarch remembers who controlled a departed target")
        .interaction(&[BOLT, IMP])
        .seats(3)
        .battlefield(P0, &[MAGMARCH, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS, IMP, MOUNTAIN])
        .hand(P1, &[BOLT])
        .battlefield(P2, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            stack(2),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            Resolve,
            Resolve,
            SEAT_THREE.controls(BEARS, 0),
            THEM.controls(IMP, 1),
        ]),
    // A target that phased out in response still has its controller, who is not "another".
    Scenario::new("Exterminator Magmarch remembers who controlled a phased-out target")
        .interaction(&[BOLT, IMP, RIPPLE])
        .seats(3)
        .battlefield(P0, &[MAGMARCH, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS, IMP, ISLAND, ISLAND])
        .hand(P1, &[RIPPLE])
        .battlefield(P2, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            stack(2),
            THEM.casts(RIPPLE),
            THEM.targets(BEARS),
            Resolve,
            Resolve,
            Resolve,
            SEAT_THREE.controls(BEARS, 0),
            THEM.controls(IMP, 1),
        ]),
    Scenario::new("Exterminator Magmarch does nothing once no other opponent has a permanent")
        .interaction(&[BOLT])
        .seats(3)
        .battlefield(P0, &[MAGMARCH, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[BEARS, MOUNTAIN])
        .hand(P2, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            stack(2),
            SEAT_THREE.casts(BOLT),
            SEAT_THREE.targets(BEARS),
            Resolve,
            Resolve,
            stack(1),
            Resolve,
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("Exterminator Magmarch does not trigger with one opponent's permanents alone")
        .interaction(&[BOLT, IMP])
        .seats(3)
        .battlefield(P0, &[MAGMARCH, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS, IMP])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            stack(0),
            THEM.controls(BEARS, 0),
        ]),
];

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (MAGMARCH, MAGMARCH_SCENARIOS),
    (BIBLIOPHILE, BIBLIOPHILE_SCENARIOS),
    (HASHATON, HASHATON_SCENARIOS),
    (TRAINING_POST, TRAINING_POST_SCENARIOS),
    (SHIKO, SHIKO_SCENARIOS),
    (HEROISM, HEROISM_SCENARIOS),
    (SOLIDARITY, SOLIDARITY_SCENARIOS),
    (STRIDEHANGAR, STRIDEHANGAR_SCENARIOS),
    (SPARKS, CHOREOGRAPHED_SPARKS_SCENARIOS),
];
