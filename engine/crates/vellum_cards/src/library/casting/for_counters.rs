//! Spells cast by paying energy rather than their mana costs, an alternative cost ([CR 118.9]): as
//! many as the spell's mana value, where Amped Raptor offers it, or the {E} that Primal Prayers
//! names.
//!
//! [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind::Energy;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{Counters, ME, Player, Resolve, THEM};

use crate::names;

const RAPTOR: &str = names::AMPED_RAPTOR;
const PRAYERS: &str = names::PRIMAL_PRAYERS;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;

const fn energy(count: u8) -> Counters {
    Counters {
        kind: Energy,
        count,
    }
}

/// `player` casts `card` for the energy a rule change names.
const fn for_energy(player: Player, card: &'static str) -> Action {
    Action::Cast {
        player: player.seat(),
        card,
        face: FaceIx::FRONT,
        // A cost that a rule change gives and no keyword names (`KeyedGrants`).
        costs: Castings::NONE.with_keyed(2),
    }
}

const RAPTOR_IN_HAND: Scenario = Scenario::setup()
    .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
    .hand(P0, &[RAPTOR]);

/// "You may cast that card by paying an amount of {E} equal to its mana value rather than paying
/// its mana cost." A player short of energy is offered no cast ([CR 118.3]): "A player can't pay a
/// cost without having the necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub const FOR_MANA_VALUE: &[Scenario] = &[
    RAPTOR_IN_HAND
        .titled("Amped Raptor casts the exiled Grizzly Bears for two energy")
        .library(P0, &[names::FOREST, BEARS, names::ISLAND])
        .actions(&[
            ME.casts(RAPTOR),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BEARS),
            ME.player_counters(Energy, 0),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Exile, names::FOREST, 1),
            ME.library_top(&[names::ISLAND]),
        ]),
    RAPTOR_IN_HAND
        .titled("Amped Raptor leaves the exiled card in exile when its cast is declined")
        .library(P0, &[BEARS, names::ISLAND])
        .actions(&[
            ME.casts(RAPTOR),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.player_counters(Energy, 2),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
    RAPTOR_IN_HAND
        .titled("Amped Raptor offers no cast of a card that costs more energy than its player has")
        .interaction(&[GIANT])
        .library(P0, &[GIANT, names::ISLAND])
        .actions(&[
            ME.casts(RAPTOR),
            Resolve,
            Resolve,
            ME.player_counters(Energy, 2),
            ME.has(Zone::Exile, GIANT, 1),
        ]),
    // "If you cast it from your hand" is still true of a creature that has left (see CR 608.2h).
    RAPTOR_IN_HAND
        .titled("Amped Raptor killed in response still exiles a card and offers its cast")
        .interaction(&[BOLT])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .library(P0, &[BEARS, names::ISLAND])
        .actions(&[
            ME.casts(RAPTOR),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(RAPTOR),
            Resolve,
            // Neither player can respond again, so the trigger resolves too.
            ME.has(Zone::Graveyard, RAPTOR, 1),
            ME.chooses(DecisionKind::CastOffer, BEARS),
            ME.player_counters(Energy, 0),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    RAPTOR_IN_HAND
        .titled("Energy its player had before pays for a sorcery Amped Raptor exiled")
        .interaction(&[DIVINATION])
        .player_counters(P0, &[energy(2)])
        .library(P0, &[DIVINATION, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(RAPTOR),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            ME.player_counters(Energy, 1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 2),
        ]),
];

/// "You may cast creature spells with mana value 3 or less by paying {E} rather than paying their
/// mana costs. If you cast a spell this way, you may cast it as though it had flash." The flash is
/// of that cost alone, and the mana cost is still offered beside it.
pub const FOR_ENERGY: &[Scenario] = &[
    Scenario::new("Primal Prayers lets its controller cast a creature for {E} on another turn")
        .at(2, P1, TurnStep::Upkeep)
        .battlefield(P0, &[PRAYERS])
        .hand(P0, &[BEARS])
        .player_counters(P0, &[energy(2)])
        .actions(&[
            // With nothing more to do, both players let it resolve.
            for_energy(ME, BEARS),
            ME.player_counters(Energy, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("With Primal Prayers a creature may still be cast for its mana cost")
        .battlefield(P0, &[PRAYERS, names::FOREST, names::FOREST])
        .hand(P0, &[BEARS])
        .player_counters(P0, &[energy(1)])
        .actions(&[
            ME.casts(BEARS),
            ME.player_counters(Energy, 1),
            ME.tapped(names::FOREST, 2),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(RAPTOR, FOR_MANA_VALUE), (PRAYERS, FOR_ENERGY)];
