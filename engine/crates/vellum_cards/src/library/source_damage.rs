//! What one source dealt: "if [this] has dealt 3 or more damage this turn"
//! ([`vellum_card::Amount::DamageBySourceThisTurn`]), and "each player dealt damage this way"
//! ([`vellum_card::Players::DamagedThisWay`]).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, P3, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const CHANDRA: &str = names::CHANDRA_FIRE_OF_KALADESH;
const ROARING_FLAME: &str = "Chandra, Roaring Flame";
const ORNITHOPTER: &str = names::ORNITHOPTER;
const SHOCK: &str = names::SHOCK;
const HEALER: &str = names::SAMITE_HEALER;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const FERVOR: &str = names::FERVOR;
const CONFINEMENT: &str = names::SOLITARY_CONFINEMENT;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// The source of damage is the object that dealt it ([CR 120.1]): "An object that deals damage is
/// the source of that damage." All of a turn's damage counts, combat damage to a creature with
/// noncombat damage to a player, and none that was prevented ([CR 615.6]): "If damage that would be
/// dealt is prevented, it never happens." A permanent that left and returned is a new object
/// ([CR 400.7]): it has "no memory of, or relation to, its previous existence."
///
/// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 615.6]: https://yawgatog.com/resources/magic-rules/#R6156
const DEALT_THIS_TURN: &[Scenario] = &[
    Scenario::new("Chandra adds combat damage to a creature to damage to a player")
        .interaction(&[SHOCK])
        .battlefield(P0, &[CHANDRA, MOUNTAIN])
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[SHOCK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CHANDRA),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, ORNITHOPTER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, ORNITHOPTER, 1),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.activates(CHANDRA, 1),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has_loyalty(ROARING_FLAME, 4),
        ]),
    Scenario::new("Chandra doesn't count another source's damage or an earlier turn's")
        .interaction(&[SHOCK])
        .battlefield(P0, &[CHANDRA, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.activates(CHANDRA, 1),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.activates(CHANDRA, 1),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            ME.creature(CHANDRA, true),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(CHANDRA, 1),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(15),
            ME.creature(CHANDRA, true),
        ]),
    Scenario::new("Chandra transforms though the damage of the ability itself was prevented")
        .interaction(&[HEALER, SHOCK])
        .permanents(
            P0,
            &[
                Permanent::new(CHANDRA).counters(CounterKind::PlusOne, 1),
                Permanent::new(HEALER),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[SHOCK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CHANDRA),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(15),
            ME.activates(CHANDRA, 1),
            ME.targets_player(THEM),
            ME.activates(HEALER, 0),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(15),
            ME.has_loyalty(ROARING_FLAME, 4),
        ]),
    Scenario::new("Chandra doesn't count damage that was prevented")
        .interaction(&[HEALER, SHOCK])
        .battlefield(P0, &[CHANDRA, HEALER, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CHANDRA),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(16),
            ME.activates(CHANDRA, 1),
            ME.targets_player(THEM),
            ME.activates(HEALER, 0),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(16),
            ME.creature(CHANDRA, true),
        ]),
    Scenario::new("Chandra that left and returned has dealt nothing yet")
        .interaction(&[CLOUDSHIFT, FERVOR])
        .battlefield(P0, &[CHANDRA, FERVOR, PLAINS])
        .hand(P0, &[CLOUDSHIFT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CHANDRA),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            // Chandra is the only creature it can target.
            ME.casts(CLOUDSHIFT),
            Resolve,
            ME.activates(CHANDRA, 1),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.creature(CHANDRA, true),
        ]),
    Scenario::new("Chandra that left in response deals her damage and isn't returned transformed")
        .interaction(&[CLOUDSHIFT, SHOCK])
        .battlefield(P0, &[CHANDRA, MOUNTAIN, PLAINS])
        .hand(P0, &[SHOCK, CLOUDSHIFT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CHANDRA),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(16),
            ME.activates(CHANDRA, 1),
            ME.targets_player(THEM),
            // Chandra is the only creature it can target.
            ME.casts(CLOUDSHIFT),
            Resolve,
            Resolve,
            THEM.life(15),
            ME.creature(CHANDRA, true),
        ]),
];

/// Each opponent dealt damage gets an emblem of their own ([CR 114.2]): "The emblem is both owned
/// and controlled by that player." The opponent whose damage was all prevented gets none
/// ([CR 615.6]): "If damage that would be dealt is prevented, it never happens."
///
/// [CR 114.2]: https://yawgatog.com/resources/magic-rules/#R1142
/// [CR 615.6]: https://yawgatog.com/resources/magic-rules/#R6156
const DEALT_THIS_WAY: &[Scenario] = &[Scenario::new(
    "Chandra gives no emblem to the one opponent of three whose damage was prevented",
)
.seats(4)
.interaction(&[CONFINEMENT])
.at(1, P0, TurnStep::PrecombatMain)
.permanents(
    P0,
    &[Permanent::new(CHANDRA)
        .transformed()
        .counters(CounterKind::Loyalty, 7)],
)
// A land to play, so that the game waits in this turn after the ability resolves.
.hand(P0, &[MOUNTAIN])
.battlefield(P2, &[CONFINEMENT])
.library(P1, &[PLAINS, PLAINS])
.library(P2, &[PLAINS, PLAINS])
.library(P3, &[PLAINS, PLAINS])
.actions(&[
    ME.activates(ROARING_FLAME, 2),
    Player(P0).life(20),
    Player(P1).life(14),
    Player(P2).life(20),
    Player(P3).life(14),
    advance_to(2, TurnStep::PrecombatMain),
    Player(P1).life(11),
    Player(P3).life(14),
    // Only the enchantment's own ability triggers. With no card to discard, it is sacrificed.
    advance_to(3, TurnStep::Upkeep),
    stack(1),
    advance_to(3, TurnStep::PrecombatMain),
    Player(P2).has(Zone::Graveyard, CONFINEMENT, 1),
    Player(P2).life(20),
    advance_to(4, TurnStep::PrecombatMain),
    Player(P3).life(11),
    Player(P1).life(11),
])];

pub(super) static BY_CARD: &[(&str, &[Scenario])] =
    &[(CHANDRA, DEALT_THIS_TURN), (CHANDRA, DEALT_THIS_WAY)];
