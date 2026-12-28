//! Rules-library scenarios for "the next [kind of] spell you cast this turn has storm"
//! ([CR 702.40a]), and for a storm spell whose copies each cast a card picked at random.
//!
//! [CR 702.40a]: https://yawgatog.com/resources/magic-rules/#R70240a

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

const NATURE: &str = names::STORM_FORCE_OF_NATURE;
const MEMORIES: &str = names::STORM_OF_MEMORIES;
/// An instant for {R} that deals 3 damage.
const BOLT: &str = names::LIGHTNING_BOLT;
/// An instant for {1}{R} that gives a creature double strike.
const RAGE: &str = names::TEMUR_BATTLE_RAGE;
/// A creature spell for {0}.
const FREE: &str = props::COLORLESS_CREATURE.card;
const COUNTER: &str = props::INSTANT.card;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;

/// Declares the only attacker and deals its damage, with the trigger on the stack.
const fn connects() -> [Action; 4] {
    [
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(NATURE),
        advance_to(1, TurnStep::CombatDamage),
    ]
}
const HIT: [Action; 4] = connects();

const GRANT: &[Scenario] = &[
    // The creature spell is no instant or sorcery, so it leaves the storm to the first Bolt, which
    // counts it. The second Bolt has none.
    Scenario::new("A creature spell cast first is counted and leaves storm to the next instant")
        .interaction(&[BOLT])
        .battlefield(P0, &[NATURE, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FREE, BOLT, BOLT])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            Resolve,
            THEM.life(17),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(FREE),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(11),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(8),
        ]),
    // Each of the two hits says that the next spell has storm, and both are about the one Bolt.
    // "If a spell has multiple instances of storm, each triggers separately" (CR 702.40b), and
    // each counts the one spell cast before the Bolt.
    Scenario::new("Two grants of storm trigger separately for the same spell")
        .interaction(&[BOLT, RAGE])
        .battlefield(P0, &[NATURE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[RAGE, BOLT])
        .actions(&[
            ME.casts(RAGE),
            Resolve,
            HIT[0],
            HIT[1],
            HIT[2],
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(3),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(5),
        ]),
    Scenario::new("Storm that no spell took ends with the turn")
        .interaction(&[BOLT])
        .battlefield(P0, &[NATURE, MOUNTAIN])
        .hand(P0, &[FREE, BOLT])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(FREE),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(14),
        ]),
    // The trigger is on the stack above the spell and copies it from its last known information
    // (see CR 608.2h). The Counterspell was cast after the Bolt, so it is not counted.
    Scenario::new("A countered spell is still copied by the storm it was given")
        .interaction(&[BOLT])
        .battlefield(P0, &[NATURE, MOUNTAIN])
        .hand(P0, &[FREE, BOLT])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(FREE),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.casts(COUNTER),
            Resolve,
            ME.has(Zone::Graveyard, BOLT, 1),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
        ]),
    // Another player's instant is not one "you cast", and storm counts it all the same. With two
    // opponents, each copy may have a target of its own.
    POD.titled("With three players, an opponent's instant is counted and doesn't take the storm")
        .interaction(&[ADELINE, URZA, REKI, BOLT])
        .battlefield(P0, &[NATURE, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P2, &[MOUNTAIN])
        .hand(P2, &[BOLT])
        .actions(&[
            HIT[0],
            HIT[1],
            Player(P2).passes(),
            HIT[2],
            attacks(ME, THEM),
            HIT[3],
            Resolve,
            THEM.life(37),
            ME.passes(),
            Player(P2).casts(BOLT),
            Player(P2).targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(34),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.targets_player(Player(P2)),
            Resolve,
            Player(P2).life(37),
            Resolve,
            THEM.life(31),
        ]),
];

const RANDOM_CASTS: &[Scenario] = &[
    // The copy resolves first and exiles one of the two Bolts, whose cast resolves before the
    // original does. The original then has the other Bolt alone to choose. The creature card and the
    // second Storm of Memories, which costs too much, are never chosen.
    Scenario::new("Each copy of Storm of Memories casts a card still in the graveyard")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[FREE, MEMORIES])
        .graveyard(P0, &[BOLT, BOLT, MEMORIES, props::VANILLA.card])
        .actions(&[
            ME.casts(FREE),
            Resolve,
            ME.casts(MEMORIES),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, BOLT, 1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
            ME.has(Zone::Exile, BOLT, 2),
            ME.has(Zone::Graveyard, MEMORIES, 2),
            ME.has(Zone::Graveyard, props::VANILLA.card, 1),
        ]),
    // The opponent's Bolt is the spell that storm counts. The one copy then takes the only card, and
    // the original finds none, since that Bolt was exiled as it resolved.
    Scenario::new("The original Storm of Memories finds nothing once its copy cast the only card")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[MEMORIES])
        .graveyard(P0, &[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.life(17),
            ME.casts(MEMORIES),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Graveyard, MEMORIES, 1),
        ]),
    Scenario::new("A card Storm of Memories exiled and nobody cast stays in exile")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[MEMORIES])
        .graveyard(P0, &[BOLT])
        .actions(&[
            ME.casts(MEMORIES),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            THEM.life(20),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Graveyard, MEMORIES, 1),
        ]),
];

/// The scenarios for the card that gives the next spell storm and the one that casts at random.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(NATURE, GRANT), (MEMORIES, RANDOM_CASTS)];
