//! What happens around an explore (see CR 701.44): abilities that trigger once a creature has
//! explored, by what it revealed, and a scry before it. Also what a surveil leaves on top of a
//! library, counted by a later instruction.

use vellum_engine::TurnStep;
use vellum_engine::state::{CounterKind, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const DIVER: &str = names::MERFOLK_CAVE_DIVER;
const NICANZIL: &str = names::NICANZIL_CURRENT_CONDUCTOR;
const TWISTS: &str = names::TWISTS_AND_TURNS;
const REVENANT: &str = names::STARVING_REVENANT;
const WALKER: &str = names::MERFOLK_BRANCHWALKER;
const GIANT: &str = names::HILL_GIANT;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// Player 0 has `watcher` and casts Merfolk Branchwalker, which explores the top card of
/// `library` as it enters.
const fn exploring(
    name: &'static str,
    watcher: &'static [&'static str],
    library: &'static [&'static str],
) -> Scenario {
    Scenario::new(name)
        .interaction(&[WALKER])
        .battlefield(P0, watcher)
        .hand(P0, &[WALKER])
        .library(P0, library)
}

/// The opponent casts Merfolk Branchwalker in their own turn, and player 0 has `watcher`.
const fn opposing(
    name: &'static str,
    watcher: &'static [&'static str],
    library: &'static [&'static str],
) -> Scenario {
    Scenario::new(name)
        .interaction(&[WALKER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, watcher)
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[WALKER])
        .library(P1, library)
}

/// Player 0 casts Merfolk Branchwalker and kills it with Shock while its ability waits on the
/// stack, so that a creature that has left explores.
const fn departed(
    name: &'static str,
    watcher: &'static [&'static str],
    library: &'static [&'static str],
) -> Scenario {
    exploring(name, watcher, library)
        .interaction(&[WALKER, names::SHOCK])
        .hand(P0, &[WALKER, names::SHOCK])
}

/// "Whenever a creature you control explores" triggers for a land, for a nonland card, with no
/// card to reveal ([CR 701.44b]): "A permanent “explores” after the process described in rule
/// 701.44a is complete, even if some or all of those actions were impossible." It also triggers
/// for a creature that has left ([CR 701.44c]): "its last known information is used to determine
/// which object explored and who controlled it."
///
/// [CR 701.44b]: https://yawgatog.com/resources/magic-rules/#R70144b
/// [CR 701.44c]: https://yawgatog.com/resources/magic-rules/#R70144c
const EXPLORES: &[Scenario] = &[
    exploring(
        "Merfolk Cave-Diver triggers once a creature has explored a land",
        &[DIVER, FOREST, FOREST],
        &[ISLAND, PLAINS],
    )
    .actions(&[
        ME.casts(WALKER),
        Resolve,
        Resolve,
        ME.has(Zone::Hand, ISLAND, 1),
        ME.pt(DIVER, 2, 4),
        stack(1),
        Resolve,
        ME.pt(DIVER, 3, 4),
        ME.pt(WALKER, 2, 1),
    ]),
    exploring(
        "Merfolk Cave-Diver triggers for a creature that explores a nonland card",
        &[DIVER, FOREST, FOREST],
        &[GIANT, PLAINS],
    )
    .actions(&[
        ME.casts(WALKER),
        Resolve,
        Resolve,
        ME.yes(),
        ME.has(Zone::Graveyard, GIANT, 1),
        stack(1),
        Resolve,
        ME.pt(DIVER, 3, 4),
        ME.pt(WALKER, 3, 2),
    ]),
    exploring(
        "Merfolk Cave-Diver triggers for an explore with no card to reveal",
        &[DIVER, FOREST, FOREST],
        &[],
    )
    .actions(&[
        ME.casts(WALKER),
        Resolve,
        Resolve,
        stack(1),
        Resolve,
        ME.pt(DIVER, 3, 4),
        ME.pt(WALKER, 3, 2),
    ]),
    departed(
        "Merfolk Cave-Diver triggers for a creature that explores after it has died",
        &[DIVER, FOREST, FOREST, names::MOUNTAIN],
        &[ISLAND, PLAINS],
    )
    .actions(&[
        ME.casts(WALKER),
        Resolve,
        stack(1),
        ME.casts(names::SHOCK),
        ME.targets(WALKER),
        Resolve,
        ME.has(Zone::Graveyard, WALKER, 1),
        Resolve,
        ME.has(Zone::Hand, ISLAND, 1),
        stack(1),
        Resolve,
        ME.pt(DIVER, 3, 4),
    ]),
    opposing(
        "Merfolk Cave-Diver doesn't trigger for an opponent's creature that explores",
        &[DIVER],
        &[ISLAND, PLAINS],
    )
    .actions(&[
        THEM.casts(WALKER),
        Resolve,
        Resolve,
        THEM.has(Zone::Hand, ISLAND, 1),
        stack(0),
        ME.pt(DIVER, 2, 4),
    ]),
    // Player 0 takes the creature with its ability on the stack and kills it: player 0 last
    // controlled it, so it is player 0 who explores, and whose creature explored.
    opposing(
        "Merfolk Cave-Diver triggers for a creature taken before it died and explored",
        &[
            DIVER,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
        ],
        &[GIANT, PLAINS],
    )
    .interaction(&[WALKER, names::CAUGHT_RED_HANDED, names::SHOCK])
    .hand(P0, &[names::CAUGHT_RED_HANDED, names::SHOCK])
    .library(P0, &[ISLAND, PLAINS])
    .actions(&[
        THEM.casts(WALKER),
        Resolve,
        THEM.passes(),
        ME.casts(names::CAUGHT_RED_HANDED),
        ME.targets(WALKER),
        Resolve,
        THEM.passes(),
        ME.casts(names::SHOCK),
        ME.targets(WALKER),
        Resolve,
        Resolve,
        ME.has(Zone::Hand, ISLAND, 1),
        THEM.library_top(&[GIANT]),
        THEM.has(Zone::Graveyard, WALKER, 1),
        ME.pt(DIVER, 3, 4),
    ]),
];

/// "Explores a land card" and "explores a nonland card" each trigger for what was revealed, and
/// neither triggers where nothing was.
const LAND_OR_NOT: &[Scenario] = &[
    exploring(
        "Nicanzil puts the land that a creature explored onto the battlefield tapped",
        &[NICANZIL, FOREST, FOREST],
        &[ISLAND, PLAINS],
    )
    .actions(&[
        ME.casts(WALKER),
        Resolve,
        Resolve,
        ME.has(Zone::Hand, ISLAND, 1),
        stack(1),
        Resolve,
        ME.picks_up_to(ISLAND),
        ME.controls(ISLAND, 1),
        ME.tapped(ISLAND, 1),
        ME.counters(NICANZIL, CounterKind::PlusOne, 0),
    ]),
    exploring(
        "Nicanzil gets a counter for a nonland card that a creature explored",
        &[NICANZIL, FOREST, FOREST],
        &[GIANT, PLAINS],
    )
    .actions(&[
        ME.casts(WALKER),
        Resolve,
        Resolve,
        ME.no(),
        ME.library_top(&[GIANT, PLAINS]),
        stack(1),
        Resolve,
        ME.counters(NICANZIL, CounterKind::PlusOne, 1),
    ]),
    exploring(
        "Nicanzil doesn't trigger for an explore with no card to reveal",
        &[NICANZIL, FOREST, FOREST],
        &[],
    )
    .actions(&[
        ME.casts(WALKER),
        Resolve,
        Resolve,
        ME.pt(WALKER, 3, 2),
        stack(0),
        ME.counters(NICANZIL, CounterKind::PlusOne, 0),
    ]),
];

/// "If a creature you control would explore, instead you scry 1, then that creature explores"
/// applies once to each explore ([CR 614.5]): "A replacement effect doesn’t invoke itself
/// repeatedly; it gets only one opportunity to affect an event".
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
const SCRY_FIRST: &[Scenario] = &[
    exploring(
        "Twists and Turns scries a card away before a creature explores the next",
        &[TWISTS, FOREST, FOREST],
        &[GIANT, ISLAND, PLAINS],
    )
    .actions(&[
        ME.casts(WALKER),
        Resolve,
        Resolve,
        ME.picks_up_to(GIANT),
        ME.has(Zone::Hand, ISLAND, 1),
        ME.pt(WALKER, 2, 1),
        ME.library_top(&[PLAINS, GIANT]),
    ]),
    exploring(
        "Two of Twists and Turns scry twice before a creature explores once",
        &[TWISTS, TWISTS, FOREST, FOREST],
        &[GIANT, SWAMP, ISLAND, PLAINS],
    )
    .actions(&[
        ME.casts(WALKER),
        Resolve,
        Resolve,
        ME.picks_up_to(GIANT),
        ME.picks_up_to(SWAMP),
        ME.has(Zone::Hand, ISLAND, 1),
        ME.library_top(&[PLAINS, GIANT, SWAMP]),
    ]),
    departed(
        "Twists and Turns scries first for a creature that explores after it has died",
        &[TWISTS, FOREST, FOREST, names::MOUNTAIN],
        &[GIANT, ISLAND, PLAINS],
    )
    .actions(&[
        ME.casts(WALKER),
        Resolve,
        ME.casts(names::SHOCK),
        ME.targets(WALKER),
        Resolve,
        ME.has(Zone::Graveyard, WALKER, 1),
        Resolve,
        ME.picks_up_to(GIANT),
        ME.has(Zone::Hand, ISLAND, 1),
        ME.library_top(&[PLAINS, GIANT]),
    ]),
    opposing(
        "Twists and Turns leaves an opponent's creature that explores alone",
        &[TWISTS],
        &[ISLAND, PLAINS],
    )
    .actions(&[
        THEM.casts(WALKER),
        Resolve,
        Resolve,
        THEM.has(Zone::Hand, ISLAND, 1),
        THEM.library_top(&[PLAINS]),
    ]),
];

/// Player 0 casts Starving Revenant with `library` to surveil 2 from.
const fn revenant(name: &'static str, library: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[SWAMP; 4])
        .hand(P0, &[REVENANT])
        .library(P0, library)
}

/// "For each card you put on top of your library" counts the cards that a surveil left there, not
/// the number surveilled less those put into the graveyard ([CR 701.25a]): "To “surveil N” means
/// to look at the top N cards of your library, then put any number of them into your graveyard
/// and the rest on top".
///
/// [CR 701.25a]: https://yawgatog.com/resources/magic-rules/#R70125a
const KEPT_ON_TOP: &[Scenario] = &[
    revenant(
        "Starving Revenant draws both cards that its surveil leaves on top",
        &[GIANT, ISLAND, PLAINS],
    )
    .actions(&[
        ME.casts(REVENANT),
        Resolve,
        Resolve,
        ME.done_picking(),
        ME.picks(GIANT),
        ME.has(Zone::Hand, GIANT, 1),
        ME.has(Zone::Hand, ISLAND, 1),
        ME.life(14),
        ME.library_top(&[PLAINS]),
    ]),
    revenant(
        "Starving Revenant draws only the card that its surveil leaves on top",
        &[GIANT, ISLAND, PLAINS],
    )
    .actions(&[
        ME.casts(REVENANT),
        Resolve,
        Resolve,
        ME.picks_up_to(GIANT),
        ME.done_picking(),
        ME.has(Zone::Graveyard, GIANT, 1),
        ME.has(Zone::Hand, ISLAND, 1),
        ME.life(17),
        ME.library_top(&[PLAINS]),
    ]),
    revenant(
        "Starving Revenant draws nothing where its surveil leaves no card on top",
        &[GIANT, ISLAND, PLAINS],
    )
    .actions(&[
        ME.casts(REVENANT),
        Resolve,
        Resolve,
        ME.picks_up_to(GIANT),
        ME.picks_up_to(ISLAND),
        ME.has_cards(Zone::Graveyard, 2),
        ME.has_cards(Zone::Hand, 0),
        ME.life(20),
        ME.library_top(&[PLAINS]),
    ]),
    revenant(
        "Starving Revenant counts one card on top where the library holds no more",
        &[GIANT],
    )
    .actions(&[
        ME.casts(REVENANT),
        Resolve,
        Resolve,
        ME.done_picking(),
        ME.has(Zone::Hand, GIANT, 1),
        ME.life(17),
    ]),
    // The surveil puts the eighth permanent card into the graveyard before the draw.
    revenant(
        "Starving Revenant's draw drains with the card it surveilled as the eighth",
        &[GIANT, ISLAND, PLAINS],
    )
    .graveyard(P0, &[GIANT; 7])
    .actions(&[
        ME.casts(REVENANT),
        Resolve,
        Resolve,
        ME.picks_up_to(GIANT),
        ME.done_picking(),
        ME.life(17),
        stack(1),
        Resolve,
        ME.life(18),
        THEM.life(19),
    ]),
    revenant(
        "Starving Revenant's draw doesn't drain with seven permanent cards",
        &[GIANT, ISLAND, PLAINS],
    )
    .graveyard(
        P0,
        &[
            GIANT,
            GIANT,
            GIANT,
            GIANT,
            GIANT,
            GIANT,
            props::SORCERY.card,
        ],
    )
    .actions(&[
        ME.casts(REVENANT),
        Resolve,
        Resolve,
        ME.picks_up_to(GIANT),
        ME.done_picking(),
        ME.life(17),
        stack(0),
        THEM.life(20),
    ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DIVER, EXPLORES),
    (NICANZIL, LAND_OR_NOT),
    (TWISTS, SCRY_FIRST),
    (REVENANT, KEPT_ON_TOP),
];
