//! Teamwork (CR 702.194): the optional tap of creatures with a total power, "becomes tapped to pay
//! a teamwork cost" ([`vellum_card::Act::TapsForTeamwork`]), a second mode for it
//! ([`vellum_card::Modal::both_if_teamwork`]), flash that it gives
//! ([`vellum_card::CastingOption::TeamworkFlash`]), a trigger on casting a spell using it
//! ([`vellum_card::TriggerEvent::CastUsingTeamwork`]) and targets that only a spell cast using it has.
//! See [CR 702.194c](https://yawgatog.com/resources/magic-rules/#R702194c): "the spell's controller
//! chooses those targets only if teamwork was used to cast that spell. Otherwise, the spell is cast
//! as if it did not have those targets."

use vellum_card::{Castings, CounterKind, DecisionKind, FaceIx};
use vellum_engine::TurnStep;
use vellum_engine::state::Zone;
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const HILL: &str = names::AGENT_MARIA_HILL;
const STRIKE: &str = names::HELICARRIER_STRIKE;
const BITE: &str = names::WIDOWS_BITE;
const ALLIANCE: &str = names::CRUEL_ALLIANCE;
const REDUCTION: &str = names::QUANTUM_REDUCTION;
const ASSISTANT: &str = names::VIRTUAL_ASSISTANT;
const ROBOT: &str = "Robot Hero Token";

/// A 3/3, a 4/4 with mana value 5 and a 2/2 with mana value 2, all without abilities or with flying.
const GIANT: &str = names::HILL_GIANT;
const ELEMENTAL: &str = names::AIR_ELEMENTAL;
const BEARS: &str = names::GRIZZLY_BEARS;

/// `player` casts `card` using teamwork.
const fn using_teamwork(player: vellum_engine::Seat, card: &'static str) -> Action {
    Action::Cast {
        player,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

const fn mode(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

/// Agent Maria Hill is tapped on the attacker's turn, and her trigger resolves before the spell.
pub const STRIKES: &[Scenario] = &[
    Scenario::new("Helicarrier Strike using teamwork deals 4 damage to an attacking creature")
        .interaction(&[HILL, GIANT])
        .battlefield(P0, &[GIANT])
        .battlefield(P1, &[HILL, names::PLAINS])
        .library(P1, &[names::ISLAND, names::SWAMP])
        .hand(P1, &[STRIKE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            using_teamwork(P1, STRIKE),
            THEM.tapped(HILL, 1),
            // Her trigger resolves without a question, and then the spell below it.
            Resolve,
            THEM.counters(HILL, CounterKind::PlusOne, 1),
            THEM.has_cards(Zone::Hand, 1),
            ME.has(Zone::Graveyard, GIANT, 1),
        ]),
    Scenario::new("Helicarrier Strike without teamwork taps no creature and deals 2 damage")
        .interaction(&[HILL, GIANT])
        .battlefield(P0, &[GIANT])
        .battlefield(P1, &[HILL, names::PLAINS])
        .hand(P1, &[STRIKE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            THEM.casts(STRIKE),
            THEM.tapped(HILL, 0),
            ME.controls(GIANT, 1),
        ]),
];

/// The creature that pays the power is tapped first, and another may be tapped past it.
pub const HILLS: &[Scenario] = &[Scenario::new(
    "Agent Maria Hill is tapped for teamwork past the power it asks and draws a card",
)
.interaction(&[ALLIANCE, GIANT])
.battlefield(P0, &[HILL, GIANT, names::SWAMP, names::SWAMP, names::SWAMP])
.battlefield(P1, &[BEARS])
.library(P0, &[names::ISLAND, names::PLAINS])
.hand(P0, &[ALLIANCE])
.actions(&[
    using_teamwork(P0, ALLIANCE),
    ME.targets(BEARS),
    ME.picks(GIANT),
    ME.picks_up_to(HILL),
    ME.tapped(GIANT, 1),
    ME.tapped(HILL, 1),
    stack(2),
    Resolve,
    ME.counters(HILL, CounterKind::PlusOne, 1),
    ME.has_cards(Zone::Hand, 1),
    Resolve,
    THEM.has(Zone::Exile, BEARS, 1),
])];

/// The spell has one target or the other, never both.
pub const ALLIANCES: &[Scenario] = &[
    Scenario::new("Cruel Alliance using teamwork exiles a creature with mana value 5")
        .interaction(&[ELEMENTAL, GIANT])
        .battlefield(P0, &[GIANT, names::SWAMP, names::SWAMP, names::SWAMP])
        // XMage begins the cast only where the other target exists too.
        .battlefield(P1, &[ELEMENTAL, BEARS])
        .hand(P0, &[ALLIANCE])
        .actions(&[
            using_teamwork(P0, ALLIANCE),
            ME.targets(ELEMENTAL),
            ME.tapped(GIANT, 1),
            Resolve,
            THEM.has(Zone::Exile, ELEMENTAL, 1),
            THEM.controls(BEARS, 1),
            ME.life(23),
        ]),
    Scenario::new(
        "Cruel Alliance without teamwork can only target a creature with a small mana value",
    )
    .interaction(&[ELEMENTAL])
    .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
    .battlefield(P1, &[ELEMENTAL, BEARS])
    .hand(P0, &[ALLIANCE])
    .actions(&[
        ME.casts(ALLIANCE),
        Resolve,
        THEM.has(Zone::Exile, BEARS, 1),
        THEM.controls(ELEMENTAL, 1),
        ME.life(20),
    ]),
];

/// One mode, or both for a tapped creature.
pub const BITES: &[Scenario] = &[
    Scenario::new("Widow's Bite using teamwork carries out both of its modes")
        .interaction(&[GIANT])
        .battlefield(P0, &[GIANT, names::SWAMP, names::SWAMP])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BITE])
        .actions(&[
            using_teamwork(P0, BITE),
            mode(0),
            ME.targets(GIANT),
            ME.targets(BEARS),
            ME.tapped(GIANT, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Widow's Bite without teamwork carries out one of its modes")
        .interaction(&[GIANT])
        .battlefield(P0, &[GIANT, names::SWAMP, names::SWAMP])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BITE])
        .actions(&[
            ME.casts(BITE),
            mode(1),
            ME.targets(BEARS),
            ME.tapped(GIANT, 0),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// "You may cast this spell as though it had flash if it's cast using teamwork."
pub const REDUCTIONS: &[Scenario] = &[
    Scenario::new("Quantum Reduction using teamwork is cast on the attacker's turn")
        .interaction(&[ELEMENTAL])
        .battlefield(P0, &[ELEMENTAL])
        .battlefield(P1, &[BEARS, names::ISLAND, names::ISLAND])
        .hand(P1, &[REDUCTION])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // The spell could be cast before attackers are declared too.
            THEM.passes(),
            ME.attacks_with(ELEMENTAL),
            using_teamwork(P1, REDUCTION),
            THEM.targets(ELEMENTAL),
            THEM.tapped(BEARS, 1),
            // Nobody can respond, so it resolves without a question.
            THEM.controls(REDUCTION, 1),
            ME.pt(ELEMENTAL, -1, 4),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("Quantum Reduction without teamwork is cast in its caster's main phase")
        .interaction(&[ELEMENTAL])
        .battlefield(P0, &[BEARS, names::ISLAND, names::ISLAND])
        .battlefield(P1, &[ELEMENTAL])
        .hand(P0, &[REDUCTION])
        .actions(&[
            ME.casts(REDUCTION),
            ME.targets(ELEMENTAL),
            ME.tapped(BEARS, 0),
            Resolve,
            THEM.pt(ELEMENTAL, -1, 4),
        ]),
];

/// "Whenever you cast a spell using teamwork", which each player's own spells alone do.
pub const ASSISTANTS: &[Scenario] = &[
    Scenario::new("Virtual Assistant pays for teamwork on the attacker's turn and makes a Robot")
        .interaction(&[STRIKE, GIANT])
        .battlefield(P0, &[GIANT])
        .battlefield(P1, &[ASSISTANT, names::PLAINS])
        .hand(P1, &[STRIKE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            using_teamwork(P1, STRIKE),
            THEM.tapped(ASSISTANT, 1),
            // The trigger resolves without a question, and then the spell below it.
            Resolve,
            THEM.token_pt(ROBOT, 1, 1),
            ME.has(Zone::Graveyard, GIANT, 1),
        ]),
    Scenario::new("Virtual Assistant makes no Robot for a spell cast without teamwork")
        .interaction(&[BITE])
        .battlefield(P0, &[ASSISTANT, names::SWAMP, names::SWAMP])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BITE])
        .actions(&[
            ME.casts(BITE),
            mode(1),
            ME.targets(BEARS),
            stack(1),
            Resolve,
            ME.controls(ROBOT, 0),
        ]),
    Scenario::new("Virtual Assistant triggers for its controller and not for either opponent")
        .seats(3)
        .interaction(&[ALLIANCE, GIANT])
        .battlefield(
            P0,
            &[ASSISTANT, GIANT, names::SWAMP, names::SWAMP, names::SWAMP],
        )
        .battlefield(P1, &[ASSISTANT, BEARS])
        .battlefield(P2, &[ASSISTANT])
        .hand(P0, &[ALLIANCE])
        .actions(&[
            using_teamwork(P0, ALLIANCE),
            ME.targets(BEARS),
            ME.picks(GIANT),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(ROBOT, 1),
            THEM.controls(ROBOT, 0),
            Player(P2).controls(ROBOT, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (STRIKE, STRIKES),
    (HILL, HILLS),
    (ALLIANCE, ALLIANCES),
    (BITE, BITES),
    (REDUCTION, REDUCTIONS),
    (ASSISTANT, ASSISTANTS),
];
