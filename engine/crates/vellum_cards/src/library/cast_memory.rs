//! What a turn and a spell remember of casting: how many spells each player cast from their own
//! hand, how many of a kind they cast, what held as a spell was cast, and how many modes were
//! chosen for it ([CR 601.2i]): "Once the steps described in 601.2a–h are completed, effects that
//! modify the characteristics of the spell as it's cast are applied, then the spell becomes
//! cast."
//!
//! [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const JEM: &str = names::JEM_LIGHTFOOTE_SKY_EXPLORER;
const LIZARD: &str = names::MAGEBANE_LIZARD;
const STEER: &str = names::STEER_CLEAR;
const RIKU: &str = names::RIKU_OF_MANY_PATHS;
const BOLT: &str = names::LIGHTNING_BOLT;
const DODGE: &str = names::ARTFUL_DODGE;
const FORK: &str = names::FORK;
const CONFLUENCE: &str = names::FIERY_CONFLUENCE;
const SLAGSTORM: &str = names::SLAGSTORM;
const STEPS: &str = names::THREE_STEPS_AHEAD;
/// A Mount, 2/2.
const MOUNT: &str = names::CAUSTIC_BRONCO;
/// A 2/4 creature, which survives 2 damage and not 4.
const TOUGH: &str = names::INVENTIVE_WINGSMITH;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const COUNTERSPELL: &str = props::INSTANT.card;
/// The 1/1 token of the third mode.
const BIRD: &str = "Bird Token";

/// `who` chooses the mode printed at `index`, counted from 0.
const fn mode(who: Player, index: u8) -> Action {
    who.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

/// "If you haven't cast a spell from your hand this turn", asked as the end step begins and as
/// the ability resolves ([CR 603.4]): "it checks the stated condition again as it resolves".
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
const FROM_HAND: &[Scenario] = &[
    Scenario::new("Jem Lightfoote draws at the end of a turn with no spell cast from hand")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[JEM])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("A spell from hand that was countered still counts for Jem Lightfoote")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[JEM, names::FOREST, names::FOREST])
        .hand(P0, &[BEARS])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BEARS),
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, BEARS, 1),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("A spell cast with flashback does not count for Jem Lightfoote")
        .interaction(&[DODGE])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[JEM, names::ISLAND])
        .graveyard(P0, &[DODGE])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            Action::Cast {
                player: P0,
                card: DODGE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("A spell cast from hand in response stops Jem Lightfoote's draw")
        .interaction(&[BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[JEM, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::End),
            stack(1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("The opponent's spell does not count for Jem Lightfoote")
        .interaction(&[BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[JEM])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// "The number of noncreature spells they've cast this turn", which is settled as the ability
/// resolves ([CR 608.2h]): "the answer is determined only once, when the effect is applied."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const OF_A_KIND: &[Scenario] = &[
    Scenario::new("Magebane Lizard counts each noncreature spell and no creature spell")
        .interaction(&[BOLT])
        .battlefield(P0, &[LIZARD, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[BOLT, THOPTER, BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.life(19),
            Resolve,
            ME.casts(THOPTER),
            stack(1),
            Resolve,
            ME.life(19),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.life(17),
            Resolve,
            THEM.life(14),
        ]),
    Scenario::new("Magebane Lizard counts a spell cast before it entered and a countered one")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[BOLT, LIZARD, BOLT])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            Resolve,
            THEM.life(20),
            ME.casts(LIZARD),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.life(18),
        ]),
    Scenario::new("Magebane Lizard counts each player's spells apart")
        .interaction(&[BOLT])
        .battlefield(P0, &[LIZARD, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.life(19),
            Resolve,
            THEM.life(17),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            // The opponent's first noncreature spell, though the turn's second.
            THEM.life(16),
        ]),
];

/// Attack with the 2/4 creature in the first turn, for Steer Clear to have a target.
const ATTACKS: [Action; 3] = [
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(TOUGH),
];

/// "If you controlled a Mount as you cast this spell": the answer is settled as the spell
/// becomes cast, and a copy, which was not cast, has none ([CR 707.10]): "a copy of a spell
/// isn't cast".
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
const AS_CAST: &[Scenario] = &[
    Scenario::new("Steer Clear deals 4 damage though the Mount is gone as it resolves")
        .interaction(&[MOUNT, TOUGH, BOLT])
        .battlefield(P0, &[MOUNT, TOUGH, names::PLAINS, names::MOUNTAIN])
        .hand(P0, &[STEER, BOLT])
        .actions(&[
            ATTACKS[0],
            ATTACKS[1],
            ATTACKS[2],
            ME.done_attacking(),
            ME.casts(STEER),
            ME.casts(BOLT),
            ME.targets(MOUNT),
            Resolve,
            ME.controls(MOUNT, 0),
            ME.controls(TOUGH, 1),
            Resolve,
            ME.controls(TOUGH, 0),
        ]),
    Scenario::new("Steer Clear deals 2 damage when only the opponent controls a Mount")
        .interaction(&[MOUNT, TOUGH])
        .battlefield(P0, &[TOUGH, names::PLAINS])
        .hand(P0, &[STEER])
        .battlefield(P1, &[MOUNT])
        .actions(&[
            ATTACKS[0],
            ATTACKS[1],
            ATTACKS[2],
            ME.casts(STEER),
            Resolve,
            ME.controls(TOUGH, 1),
        ]),
    Scenario::new("A copy of Steer Clear deals 2 damage where the spell itself deals 4")
        .interaction(&[MOUNT, TOUGH, FORK])
        .battlefield(
            P0,
            &[
                MOUNT,
                TOUGH,
                names::PLAINS,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[STEER, FORK])
        .actions(&[
            ATTACKS[0],
            ATTACKS[1],
            ATTACKS[2],
            ME.done_attacking(),
            ME.casts(STEER),
            ME.casts(FORK),
            Resolve,
            stack(2),
            Resolve,
            ME.controls(TOUGH, 1),
            Resolve,
            ME.controls(TOUGH, 0),
        ]),
];

/// "Whenever you cast a modal spell, choose up to X, where X is the number of times you chose a
/// mode for that spell" ([CR 700.2d]): "If a particular mode is chosen multiple times, the spell
/// is treated as if that mode appeared that many times in sequence."
///
/// [CR 700.2d]: https://yawgatog.com/resources/magic-rules/#R7002d
const MODES_CHOSEN: &[Scenario] = &[
    Scenario::new("One mode chosen for a spell gives Riku's controller one mode")
        .interaction(&[SLAGSTORM])
        .battlefield(
            P0,
            &[RIKU, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN],
        )
        .hand(P0, &[SLAGSTORM])
        .actions(&[
            ME.casts(SLAGSTORM),
            mode(ME, 1),
            mode(ME, 1),
            stack(2),
            Resolve,
            ME.counters(RIKU, CounterKind::PlusOne, 1),
            ME.pt(RIKU, 4, 4),
            Resolve,
            ME.life(17),
            THEM.life(17),
        ]),
    Scenario::new("A mode chosen three times gives Riku's controller three modes")
        .interaction(&[CONFLUENCE])
        .battlefield(
            P0,
            &[
                RIKU,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[CONFLUENCE])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.casts(CONFLUENCE),
            mode(ME, 1),
            mode(ME, 1),
            mode(ME, 1),
            mode(ME, 0),
            mode(ME, 1),
            mode(ME, 2),
            stack(2),
            Resolve,
            ME.has(Zone::Exile, names::FOREST, 1),
            ME.counters(RIKU, CounterKind::PlusOne, 1),
            ME.controls(BIRD, 1),
            Resolve,
            THEM.life(14),
            // "Until the end of your next turn, you may play it."
            ME.plays(names::FOREST),
            ME.controls(names::FOREST, 1),
        ]),
    Scenario::new("Riku's controller may choose fewer modes than a spree spell had")
        .interaction(&[STEPS])
        .battlefield(
            P0,
            &[
                RIKU,
                props::VANILLA.card,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[STEPS])
        .library(P0, &[names::FOREST, names::FOREST, names::FOREST])
        .actions(&[
            ME.casts(STEPS),
            mode(ME, 1),
            mode(ME, 2),
            ME.targets(props::VANILLA.card),
            mode(ME, 2),
            ME.answers(DecisionKind::Mode, Pick::Pass),
            stack(2),
            Resolve,
            ME.counters(RIKU, CounterKind::PlusOne, 0),
            ME.has_cards(Zone::Exile, 0),
            ME.controls(BIRD, 1),
            Resolve,
            ME.controls(props::VANILLA.card, 2),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Riku does not trigger on a spell with no modes")
        .interaction(&[BOLT])
        .battlefield(P0, &[RIKU, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.counters(RIKU, CounterKind::PlusOne, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (JEM, FROM_HAND),
    (LIZARD, OF_A_KIND),
    (STEER, AS_CAST),
    (RIKU, MODES_CHOSEN),
];
