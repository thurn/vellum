//! Delayed next-spell search for lesser mana value ([CR 603.7]), exile-cast permission while
//! controlling a planeswalker subtype and reveal-until greater mana value ([CR 608.2h]),
//! draw replacement for cycling another nonland card ([CR 614.1], [CR 702.29a]), and more loyalty
//! abilities of each planeswalker in one turn ([CR 606.3]).
//!
//! [CR 603.7]: https://yawgatog.com/resources/magic-rules/#R6037
//! [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//! [CR 614.1]: https://yawgatog.com/resources/magic-rules/#R6141
//! [CR 702.29a]: https://yawgatog.com/resources/magic-rules/#R70229a

use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const VIVIEN: &str = names::VIVIEN_MONSTERS_ADVOCATE;
const LUKKA: &str = names::LUKKA_COPPERCOAT_OUTCAST;
const CYCLONE: &str = names::UNPREDICTABLE_CYCLONE;
const BEARS: &str = names::GRIZZLY_BEARS;
const ELVES: &str = names::LLANOWAR_ELVES;
const GIANT: &str = names::HILL_GIANT;
const DRAKE: &str = names::PENDRELL_DRAKE;
const MEADOW: &str = names::DRIFTING_MEADOW;
const BOLT: &str = names::LIGHTNING_BOLT;
const SPITFIRE: &str = names::CHANDRAS_SPITFIRE;
const ELEMENTAL: &str = names::WILDFIRE_ELEMENTAL;
const VEIL: &str = names::THE_CHAIN_VEIL;
const JACE: &str = names::JACE_BELEREN;
const EMPEROR: &str = names::THE_WANDERING_EMPEROR;
const ISLAND: &str = names::ISLAND;
const TUNDRA: &str = names::TUNDRA;
/// The Chain Veil's "{4}, {T}" ability.
const ONCE_MORE: u8 = 1;
/// Jace Beleren's "+2: Each player draws a card."
const EACH_DRAWS: u8 = 0;
/// Jace Beleren's "−1: Target player draws a card."
const ONE_DRAWS: u8 = 1;
/// The Wandering Emperor's "−1: Create a 2/2 white Samurai creature token with vigilance."
const SAMURAI: u8 = 2;

const fn castable(zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card,
        available,
    })
}

/// Vivien, Monsters' Advocate's -2 creates a delayed trigger for the next creature spell cast
/// this turn that searches for a creature card with lesser mana value and fires only once
/// ([CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)).
pub const VIVIEN_DELAYED_SEARCH: &[Scenario] = &[Scenario::new(
    "Vivien -2 searches for a lesser-mana-value creature on next creature spell only",
)
.interaction(&[ELVES])
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[
        VIVIEN,
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::FOREST,
    ],
)
.hand(P0, &[BEARS, BEARS])
.library(P0, &[ELVES, GIANT, names::FOREST])
.actions(&[
    // Activate -2 (ability 3).
    ME.activates(VIVIEN, 3),
    Resolve,
    // First creature spell (MV 2) triggers the delayed search for MV < 2 (Llanowar Elves).
    ME.casts(BEARS),
    Resolve,
    ME.picks_up_to(ELVES),
    ME.has(Zone::Battlefield, ELVES, 1),
    // Finish resolving the first Grizzly Bears.
    Resolve,
    ME.has(Zone::Battlefield, BEARS, 1),
    // Second creature spell this turn does not trigger the delayed ability again.
    ME.casts(BEARS),
    Resolve,
    ME.has(Zone::Battlefield, BEARS, 2),
    ME.has(Zone::Battlefield, ELVES, 1),
])];

/// Lukka, Coppercoat Outcast's +1 grants conditional exile-cast permission while controlling a
/// Lukka planeswalker, and his -2 reveals until a creature card with greater mana value than
/// the exiled creature's last-known mana value ([CR 608.2h]). His -7 has all of his
/// controller's creatures deal damage at once.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const LUKKA_EXILE_AND_REVEAL: &[Scenario] = &[
    Scenario::new("Spitfire and Wildfire Elemental each trigger once for Lukka's damage")
        .interaction(&[SPITFIRE, ELEMENTAL])
        .battlefield(P0, &[SPITFIRE, ELEMENTAL])
        .permanents(
            P0,
            &[Permanent::new(LUKKA).counters(CounterKind::Loyalty, 7)],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELEMENTAL),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.pt(SPITFIRE, 1, 3),
            ME.pt(ELEMENTAL, 3, 3),
            ME.activates(LUKKA, 2),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, SPITFIRE),
            stack(2),
            THEM.life(13),
            Resolve,
            Resolve,
            ME.pt(SPITFIRE, 5, 3),
            ME.pt(ELEMENTAL, 4, 3),
        ]),
    Scenario::new("Lukka +1 allows casting exiled creature cards only while controlling a Lukka")
        .interaction(&[ELVES, BOLT])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                LUKKA,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[names::FOREST])
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[BOLT, BOLT])
        .library(P0, &[BEARS, ELVES, names::FOREST, names::FOREST])
        .actions(&[
            ME.activates(LUKKA, 0),
            Resolve,
            castable(Zone::Exile, BEARS, true),
            castable(Zone::Exile, ELVES, true),
            castable(Zone::Exile, names::FOREST, false),
            // Cast Grizzly Bears from exile while Lukka is on the battlefield.
            ME.casts(BEARS),
            Resolve,
            ME.has(Zone::Battlefield, BEARS, 1),
            // Opponent kills Lukka (6 loyalty) with two Lightning Bolts.
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(LUKKA),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(LUKKA),
            advance_to(3, TurnStep::PrecombatMain),
            ME.has(Zone::Graveyard, LUKKA, 1),
            // Without a Lukka planeswalker, Llanowar Elves can no longer be cast from exile.
            castable(Zone::Exile, ELVES, false),
        ]),
    Scenario::new(
        "Lukka -2 reveals until a creature with greater mana value than the exiled target",
    )
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[LUKKA, BEARS, ELVES])
    .interaction(&[ELVES])
    .library(P0, &[BEARS, names::FOREST, GIANT])
    .actions(&[
        ME.activates(LUKKA, 1),
        ME.targets(BEARS),
        Resolve,
        ME.has(Zone::Exile, BEARS, 1),
        ME.has(Zone::Battlefield, GIANT, 1),
        ME.has_cards(Zone::Library, 2),
    ]),
];

/// Unpredictable Cyclone replaces draws from cycling another nonland card with exiling until a
/// card sharing a card type is found and offering a free cast, while leaving land cycling draws
/// untouched ([CR 614.1], [CR 702.29a]).
///
/// [CR 614.1]: https://yawgatog.com/resources/magic-rules/#R6141
/// [CR 702.29a]: https://yawgatog.com/resources/magic-rules/#R70229a
pub const CYCLONE_CYCLING_REPLACEMENT: &[Scenario] = &[
    Scenario::new("Unpredictable Cyclone replaces cycling a nonland creature card with free cast")
        .interaction(&[DRAKE])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[CYCLONE, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[DRAKE])
        .library(P0, &[names::FOREST, GIANT, names::FOREST])
        .actions(&[
            ME.activates(DRAKE, 0),
            Resolve,
            // Choose to cast Hill Giant without paying its mana cost.
            ME.chooses(DecisionKind::CastOffer, GIANT),
            Resolve,
            ME.has(Zone::Battlefield, GIANT, 1),
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("Unpredictable Cyclone does not replace cycling a land card")
        .interaction(&[MEADOW])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[CYCLONE, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[MEADOW])
        .library(P0, &[GIANT, names::FOREST])
        .actions(&[
            ME.activates(MEADOW, 2),
            Resolve,
            ME.has(Zone::Hand, GIANT, 1),
            ME.has(Zone::Battlefield, GIANT, 0),
        ]),
];

/// The Chain Veil lets its player activate one more loyalty ability of each planeswalker they
/// control this turn, each time its ability resolves. It is an exception to [CR 606.3]: "A player may
/// activate a loyalty ability of a permanent they control any time they have priority and the stack
/// is empty during a main phase of their turn, but only if no player has previously activated a
/// loyalty ability of that permanent that turn."
///
/// [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
pub const MORE_LOYALTY_ABILITIES: &[Scenario] = &[
    Scenario::new("The Chain Veil allows a second, different loyalty ability for one turn")
        .interaction(&[JACE])
        .battlefield(P0, &[VEIL, JACE, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.can_activate(JACE, false),
            ME.activates(VEIL, ONCE_MORE),
            // The effect starts as the ability resolves.
            ME.can_activate(JACE, false),
            Resolve,
            ME.can_activate(JACE, true),
            ME.activates(JACE, ONE_DRAWS),
            ME.targets_player(ME),
            // The stack isn't empty, and this was the only extra activation.
            ME.can_activate(JACE, false),
            Resolve,
            ME.has_loyalty(JACE, 4),
            ME.can_activate(JACE, false),
            advance_to(3, TurnStep::PrecombatMain),
            // A loyalty ability was activated, so The Chain Veil's first ability didn't trigger.
            ME.life(20),
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.has_loyalty(JACE, 6),
            ME.can_activate(JACE, false),
        ]),
    Scenario::new("The Chain Veil's ability resolves twice for three loyalty abilities")
        .interaction(&[JACE, names::VOLTAIC_KEY])
        .battlefield(P0, &[VEIL, JACE, names::VOLTAIC_KEY])
        .permanents(P0, &[Permanent::new(ISLAND); 9])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.activates(VEIL, ONCE_MORE),
            Resolve,
            ME.activates(names::VOLTAIC_KEY, 0),
            ME.targets(VEIL),
            Resolve,
            ME.activates(VEIL, ONCE_MORE),
            Resolve,
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.can_activate(JACE, true),
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.has_loyalty(JACE, 9),
            ME.can_activate(JACE, false),
        ]),
    Scenario::new("A planeswalker cast after The Chain Veil's ability resolved activates twice")
        .interaction(&[JACE])
        .hand(P0, &[JACE])
        .battlefield(P0, &[VEIL])
        .permanents(P0, &[Permanent::new(ISLAND); 7])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.activates(VEIL, ONCE_MORE),
            Resolve,
            ME.casts(JACE),
            Resolve,
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.can_activate(JACE, true),
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.has_loyalty(JACE, 7),
            ME.can_activate(JACE, false),
        ]),
    Scenario::new("An opponent's planeswalker you gain control of activates twice for the Veil")
        .interaction(&[JACE, names::CONFISCATE])
        .hand(P0, &[names::CONFISCATE])
        .battlefield(P0, &[VEIL])
        .permanents(P0, &[Permanent::new(ISLAND); 10])
        .library(P0, &[ISLAND; 4])
        .battlefield(P1, &[JACE])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.activates(VEIL, ONCE_MORE),
            Resolve,
            ME.casts(names::CONFISCATE),
            ME.targets(JACE),
            Resolve,
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.can_activate(JACE, true),
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.has_loyalty(JACE, 7),
            ME.can_activate(JACE, false),
        ]),
    Scenario::new("A planeswalker that leaves and returns has its extra loyalty ability again")
        .interaction(&[JACE, names::FLICKER])
        .hand(P0, &[names::FLICKER])
        .battlefield(P0, &[VEIL, JACE])
        .permanents(P0, &[Permanent::new(TUNDRA); 6])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.activates(VEIL, ONCE_MORE),
            Resolve,
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.can_activate(JACE, false),
            ME.casts(names::FLICKER),
            ME.targets(JACE),
            Resolve,
            ME.has_loyalty(JACE, 3),
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.can_activate(JACE, true),
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.has_loyalty(JACE, 7),
            ME.can_activate(JACE, false),
        ]),
    Scenario::new("The Chain Veil adds an activation to the two that Oath of Teferi allows")
        .interaction(&[JACE, names::OATH_OF_TEFERI])
        .battlefield(P0, &[VEIL, JACE, names::OATH_OF_TEFERI])
        .permanents(P0, &[Permanent::new(ISLAND); 4])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.can_activate(JACE, false),
            ME.activates(VEIL, ONCE_MORE),
            Resolve,
            ME.can_activate(JACE, true),
            ME.activates(JACE, EACH_DRAWS),
            Resolve,
            ME.has_loyalty(JACE, 9),
            ME.can_activate(JACE, false),
        ]),
];

/// The Chain Veil's "if you didn't activate a loyalty ability of a planeswalker this turn" counts
/// the abilities its player activated, whatever became of them or of the planeswalker. It is asked
/// as the ability would trigger and again as it resolves ([CR 603.4]): "If the ability triggers, it
/// checks the stated condition again as it resolves."
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
pub const LOYALTY_ABILITIES_COUNTED: &[Scenario] = &[
    Scenario::new("The Chain Veil costs 2 life in a turn with no loyalty ability activated")
        .interaction(&[JACE])
        .battlefield(P0, &[VEIL, JACE])
        .actions(&[
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.life(18),
            THEM.life(20),
        ]),
    Scenario::new("A planeswalker that left still counts for The Chain Veil's first ability")
        .interaction(&[JACE])
        .battlefield(P0, &[VEIL])
        .permanents(
            P0,
            &[Permanent::new(JACE).counters(CounterKind::Loyalty, 1)],
        )
        .library(P0, &[ISLAND; 2])
        .actions(&[
            ME.activates(JACE, ONE_DRAWS),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Graveyard, JACE, 1),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.life(20),
        ]),
    Scenario::new("A countered loyalty ability was activated, so another needs The Chain Veil")
        .interaction(&[JACE, names::STIFLE])
        .battlefield(P0, &[VEIL, JACE, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[names::STIFLE])
        .library(P0, &[ISLAND; 2])
        .library(P1, &[ISLAND; 2])
        .actions(&[
            ME.activates(JACE, EACH_DRAWS),
            ME.passes(),
            THEM.casts(names::STIFLE),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            ME.has_loyalty(JACE, 5),
            ME.can_activate(JACE, false),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.life(20),
        ]),
    Scenario::new("A loyalty ability activated in response stops The Chain Veil's life loss")
        .interaction(&[EMPEROR])
        .hand(P0, &[EMPEROR])
        .battlefield(P0, &[VEIL])
        .permanents(P0, &[Permanent::new(names::PLAINS); 4])
        .actions(&[
            advance_to(1, TurnStep::End),
            stack(1),
            ME.casts(EMPEROR),
            Resolve,
            ME.activates(EMPEROR, SAMURAI),
            Resolve,
            stack(1),
            Resolve,
            ME.life(20),
        ]),
    POD.titled("Another player's loyalty ability doesn't count for The Chain Veil's player")
        .interaction(&[EMPEROR, ADELINE, URZA, REKI])
        .battlefield(P0, &[VEIL, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P2, &[EMPEROR])
        .permanents(P2, &[Permanent::new(names::PLAINS); 4])
        .actions(&[
            ME.passes(),
            Player(P2).casts(EMPEROR),
            Resolve,
            ME.passes(),
            Player(P2).activates(EMPEROR, SAMURAI),
            Resolve,
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.life(38),
            THEM.life(40),
            Player(P2).life(40),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (VIVIEN, VIVIEN_DELAYED_SEARCH),
    (LUKKA, LUKKA_EXILE_AND_REVEAL),
    (CYCLONE, CYCLONE_CYCLING_REPLACEMENT),
    (VEIL, MORE_LOYALTY_ABILITIES),
    (VEIL, LOYALTY_ABILITIES_COUNTED),
];
