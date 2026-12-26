//! Delayed next-spell search for lesser mana value ([CR 603.7]), exile-cast permission while
//! controlling a planeswalker subtype and reveal-until greater mana value ([CR 608.2h]), and
//! draw replacement for cycling another nonland card ([CR 614.1], [CR 702.29a]).
//!
//! [CR 603.7]: https://yawgatog.com/resources/magic-rules/#R6037
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//! [CR 614.1]: https://yawgatog.com/resources/magic-rules/#R6141
//! [CR 702.29a]: https://yawgatog.com/resources/magic-rules/#R70229a

use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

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

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (VIVIEN, VIVIEN_DELAYED_SEARCH),
    (LUKKA, LUKKA_EXILE_AND_REVEAL),
    (CYCLONE, CYCLONE_CYCLING_REPLACEMENT),
];
