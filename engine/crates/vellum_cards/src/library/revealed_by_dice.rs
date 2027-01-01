//! An optional reveal that each die a player rolls offers, taken once each turn by its source, and
//! the ability that triggers on what it revealed: "Whenever you roll a die, you may reveal the top
//! card of your library. Do this only once each turn. Whenever you reveal a card with mana value less
//! than the result this way, you may exile it." Declining leaves the reveal for a later die
//! ([CR 603.2h]), and the reveal is what uses it up, whatever becomes of the card. Priority Boarding.
//!
//! [CR 603.2h]: https://yawgatog.com/resources/magic-rules/#R6032h

use vellum_card::Zone;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BOARDING: &str = names::PRIORITY_BOARDING;
/// "{2}{G}: Roll a six-sided die."
const ACROBATS: &str = names::ATOMWHEEL_ACROBATS;
/// "{1}, {T}: Roll X six-sided dice, where X is the number of Bobbleheads you control."
const BOBBLEHEAD: &str = names::LUCK_BOBBLEHEAD;
const DISENCHANT: &str = names::DISENCHANT;
const FLICKER: &str = names::FLICKER;
const STEAL: &str = names::STEAL_ENCHANTMENT;
const SCOUR: &str = names::THOUGHT_SCOUR;
const RECLAIM: &str = names::RECLAIM;
/// Its mana value is 2.
const BEARS: &str = names::GRIZZLY_BEARS;
/// Its mana value is 4.
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A sorcery with mana value 1.
const SPIKE: &str = names::LAVA_SPIKE;
const INSTANT: &str = props::INSTANT.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// Whether player 0 can cast `card` from exile now.
const fn castable(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Exile,
        card,
        available,
    })
}

/// Player 0 rolls one die at a time with Atomwheel Acrobats.
const ONE_DIE: Scenario = Scenario::setup()
    .interaction(&[ACROBATS])
    .battlefield(P0, &[BOARDING, ACROBATS, PLAINS, PLAINS, ISLAND, MOUNTAIN])
    .permanents(P0, &[Permanent::new(FOREST); 9]);

/// Player 0 rolls two dice at once with a Luck Bobblehead, so two triggers wait together.
const TWO_DICE: Scenario = Scenario::setup().interaction(&[BOBBLEHEAD]).battlefield(
    P0,
    &[BOARDING, BOBBLEHEAD, BOBBLEHEAD, FOREST, PLAINS, PLAINS],
);

const BOARDINGS: &[Scenario] = &[
    ONE_DIE
        .titled("declining Priority Boarding's reveal keeps it for a later die that turn")
        .library(P0, &[BEARS, ISLAND])
        .rolls(&[5, 3])
        .actions(&[
            ME.activates(ACROBATS, 1),
            Resolve,
            stack(1),
            Resolve,
            ME.no(),
            ME.has_cards(Zone::Library, 2),
            ME.activates(ACROBATS, 1),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, BEARS, 1),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    ONE_DIE
        .titled("a card with mana value equal to the result uses up Priority Boarding's reveal")
        .library(P0, &[GIANT, ISLAND])
        .rolls(&[4, 6])
        .actions(&[
            ME.activates(ACROBATS, 1),
            Resolve,
            Resolve,
            ME.yes(),
            stack(0),
            ME.has(Zone::Exile, GIANT, 0),
            ME.activates(ACROBATS, 1),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Library, 2),
        ]),
    ONE_DIE
        .titled("leaving the card Priority Boarding revealed in the library uses up its reveal")
        .library(P0, &[BEARS, ISLAND])
        .rolls(&[5, 6])
        .actions(&[
            ME.activates(ACROBATS, 1),
            Resolve,
            Resolve,
            ME.yes(),
            stack(1),
            Resolve,
            ME.no(),
            ME.has(Zone::Exile, BEARS, 0),
            ME.activates(ACROBATS, 1),
            Resolve,
            stack(0),
        ]),
    TWO_DICE
        .titled("two dice trigger Priority Boarding twice and one reveal is the only one")
        .library(P0, &[ISLAND, BEARS])
        .rolls(&[5, 6])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, BOARDING),
            stack(2),
            Resolve,
            ME.yes(),
            stack(2),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, ISLAND, 1),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Library, 1),
        ]),
    TWO_DICE
        .titled("Priority Boarding's controller declines one die to reveal for the other")
        .library(P0, &[GIANT, BEARS])
        .rolls(&[6, 3])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, BOARDING),
            stack(2),
            Resolve,
            ME.no(),
            stack(1),
            Resolve,
            ME.yes(),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, GIANT, 1),
        ]),
    TWO_DICE
        .titled(
            "a second trigger offers no reveal after Priority Boarding revealed and was destroyed",
        )
        .interaction(&[BOBBLEHEAD, DISENCHANT])
        .hand(P0, &[DISENCHANT])
        .library(P0, &[ISLAND, BEARS])
        .rolls(&[5, 6])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, BOARDING),
            stack(2),
            Resolve,
            ME.yes(),
            stack(2),
            ME.casts(DISENCHANT),
            ME.targets(BOARDING),
            Resolve,
            ME.has(Zone::Graveyard, BOARDING, 1),
            Resolve,
            ME.no(),
            stack(1),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Library, 2),
        ]),
    TWO_DICE
        .titled("two triggers of a destroyed Priority Boarding offer one reveal between them")
        .interaction(&[BOBBLEHEAD, DISENCHANT])
        .hand(P0, &[DISENCHANT])
        .library(P0, &[ISLAND, BEARS])
        .rolls(&[5, 6])
        .actions(&[
            ME.activates(BOBBLEHEAD, 1),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, BOARDING),
            ME.casts(DISENCHANT),
            ME.targets(BOARDING),
            Resolve,
            stack(2),
            Resolve,
            ME.yes(),
            Resolve,
            ME.no(),
            stack(1),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Library, 2),
        ]),
    ONE_DIE
        .titled("a Priority Boarding that left and returned offers a reveal of its own")
        .interaction(&[ACROBATS, FLICKER])
        .hand(P0, &[FLICKER])
        .library(P0, &[GIANT, ISLAND])
        .rolls(&[3, 6])
        .actions(&[
            ME.activates(ACROBATS, 1),
            Resolve,
            Resolve,
            ME.yes(),
            stack(0),
            ME.casts(FLICKER),
            ME.targets(BOARDING),
            Resolve,
            ME.activates(ACROBATS, 1),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, GIANT, 1),
        ]),
    ONE_DIE
        .titled("a player who takes a used Priority Boarding may still reveal that turn")
        .interaction(&[ACROBATS, STEAL])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[ACROBATS, ISLAND, ISLAND, FOREST, FOREST, FOREST])
        .hand(P1, &[STEAL])
        .library(P0, &[GIANT, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .rolls(&[3, 6])
        .actions(&[
            THEM.passes(),
            ME.activates(ACROBATS, 1),
            Resolve,
            Resolve,
            ME.yes(),
            stack(0),
            THEM.casts(STEAL),
            Resolve,
            THEM.controls(BOARDING, 1),
            THEM.activates(ACROBATS, 1),
            Resolve,
            stack(1),
            Resolve,
            THEM.yes(),
            Resolve,
            THEM.yes(),
            THEM.has(Zone::Exile, ISLAND, 1),
        ]),
    ONE_DIE
        .titled("the player who took Priority Boarding reveals and plays their own card")
        .interaction(&[ACROBATS, STEAL])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[ACROBATS, ISLAND, ISLAND, FOREST, FOREST, FOREST])
        .hand(P1, &[STEAL])
        .library(P0, &[GIANT, ISLAND])
        .library(P1, &[MOUNTAIN, ISLAND])
        .rolls(&[5])
        .actions(&[
            THEM.casts(STEAL),
            Resolve,
            THEM.activates(ACROBATS, 1),
            Resolve,
            stack(1),
            Resolve,
            THEM.yes(),
            Resolve,
            THEM.yes(),
            THEM.has(Zone::Exile, MOUNTAIN, 1),
            THEM.plays(MOUNTAIN),
            THEM.controls(MOUNTAIN, 1),
        ]),
    ONE_DIE
        .titled("an empty library leaves Priority Boarding's reveal for a later die")
        .interaction(&[ACROBATS, SCOUR, RECLAIM, BOLT])
        .hand(P0, &[SCOUR, RECLAIM])
        .graveyard(P0, &[BOLT])
        .library(P0, &[ISLAND; 3])
        .rolls(&[5, 5])
        .actions(&[
            ME.casts(SCOUR),
            ME.targets_player(ME),
            Resolve,
            ME.has_cards(Zone::Library, 0),
            ME.activates(ACROBATS, 1),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.casts(RECLAIM),
            ME.targets(BOLT),
            Resolve,
            ME.activates(ACROBATS, 1),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, BOLT, 1),
        ]),
    ONE_DIE
        .titled("a card milled after Priority Boarding revealed it is not exiled")
        .interaction(&[ACROBATS, SCOUR, BOLT])
        .hand(P0, &[SCOUR])
        .library(P0, &[BOLT, FOREST, ISLAND, BEARS])
        .rolls(&[5])
        .actions(&[
            ME.activates(ACROBATS, 1),
            Resolve,
            Resolve,
            ME.yes(),
            stack(1),
            ME.casts(SCOUR),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, BOLT, 1),
            ME.has_cards(Zone::Exile, 0),
        ]),
    ONE_DIE
        .titled("a land Priority Boarding exiled is played as the turn's land")
        .library(P0, &[ISLAND, ISLAND])
        .rolls(&[3])
        .actions(&[
            ME.activates(ACROBATS, 1),
            Resolve,
            Resolve,
            ME.yes(),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, ISLAND, 1),
            ME.plays(ISLAND),
            ME.controls(ISLAND, 2),
        ]),
    ONE_DIE
        .titled("a sorcery Priority Boarding exiled in the upkeep waits for the main phase")
        .interaction(&[ACROBATS, SPIKE, BOLT])
        .at(1, P0, TurnStep::Upkeep)
        // Something else to cast, so that player 0 is asked.
        .hand(P0, &[INSTANT, BOLT])
        .library(P0, &[SPIKE, ISLAND, ISLAND])
        .rolls(&[3])
        .actions(&[
            ME.activates(ACROBATS, 1),
            Resolve,
            Resolve,
            ME.yes(),
            Resolve,
            ME.yes(),
            castable(SPIKE, false),
            advance_to(1, TurnStep::PrecombatMain),
            castable(SPIKE, true),
            ME.casts(SPIKE),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    ONE_DIE
        .titled("an instant Priority Boarding exiled can't be cast on the next turn")
        .interaction(&[ACROBATS, BOLT])
        .hand(P0, &[INSTANT])
        .library(P0, &[BOLT, ISLAND, ISLAND])
        .rolls(&[3])
        .actions(&[
            ME.activates(ACROBATS, 1),
            Resolve,
            Resolve,
            ME.yes(),
            Resolve,
            ME.yes(),
            castable(BOLT, true),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            castable(BOLT, false),
        ]),
];

/// The scenarios by the card that has the effect.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(BOARDING, BOARDINGS)];
