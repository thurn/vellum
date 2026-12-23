//! Monocolored hybrid symbols, such as {2/G}, in the costs of spells.

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, Assertion, ME, Resolve, THEM, advance_to, stack};

use crate::names;

/// {2/G}{2/U}{2/R}, a 4/3 that draws a card and discards one as it enters.
const TAWNYBACK: &str = names::TEMUR_TAWNYBACK;

/// Temur Tawnyback cast with `lands`, all of which pay for it.
const fn cast_with(name: &'static str, lands: &'static [&'static str]) -> Scenario {
    const CAST: Scenario = Scenario::new("Temur Tawnyback")
        .hand(P0, &[TAWNYBACK])
        .actions(&[
            ME.casts(TAWNYBACK),
            stack(1),
            Resolve,
            ME.controls(TAWNYBACK, 1),
        ]);
    CAST.titled(name).battlefield(P0, lands)
}

/// Whether Temur Tawnyback can be cast.
const fn can_cast(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card: TAWNYBACK,
        available,
    })
}

/// Each symbol is one mana of its color or two of any type, whatever pays the others (see
/// CR 107.4e): "a monocolored hybrid symbol such as {2/B} can be paid with either one black
/// mana or two mana of any type".
pub(super) const PAYMENTS: &[Scenario] = &[
    cast_with(
        "Temur Tawnyback paid for with one mana of each of its colors",
        &[names::FOREST, names::ISLAND, names::MOUNTAIN],
    ),
    cast_with(
        "Temur Tawnyback paid for with six white mana",
        &[names::PLAINS; 6],
    ),
    cast_with(
        "Temur Tawnyback paid for with two of its colors and two white mana",
        &[names::FOREST, names::ISLAND, names::PLAINS, names::PLAINS],
    ),
    Scenario::new("Five mana of no color of Temur Tawnyback's cannot pay for it")
        .hand(P0, &[TAWNYBACK])
        .battlefield(P0, &[names::PLAINS; 5])
        .actions(&[advance_to(1, TurnStep::PrecombatMain), can_cast(false)]),
    Scenario::new("Temur Tawnyback is paid for with the fewest lands")
        .hand(P0, &[TAWNYBACK])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::FOREST,
                names::ISLAND,
                names::MOUNTAIN,
            ],
        )
        .actions(&[
            ME.casts(TAWNYBACK),
            stack(1),
            ME.tapped(names::PLAINS, 0),
            Resolve,
            ME.controls(TAWNYBACK, 1),
        ]),
];

/// A reduction by generic mana lowers only a symbol paid as {2} (see CR 118.7a), and a minimum
/// counts the mana of whichever halves are paid.
pub(super) const CHANGED: &[Scenario] = &[
    Scenario::new("Helm of Awakening makes six mana for Temur Tawnyback five")
        .interaction(&[names::HELM_OF_AWAKENING])
        .hand(P0, &[TAWNYBACK])
        .battlefield(P0, &[names::PLAINS; 5])
        .battlefield(P1, &[names::HELM_OF_AWAKENING])
        .actions(&[ME.casts(TAWNYBACK), Resolve, ME.controls(TAWNYBACK, 1)]),
    Scenario::new("Helm of Awakening takes nothing off Temur Tawnyback's colored halves")
        .interaction(&[names::HELM_OF_AWAKENING])
        .hand(P0, &[TAWNYBACK])
        .battlefield(P0, &[names::FOREST, names::ISLAND])
        .battlefield(P1, &[names::HELM_OF_AWAKENING])
        .actions(&[advance_to(1, TurnStep::PrecombatMain), can_cast(false)]),
    Scenario::new("Two Helms of Awakening pay for a symbol of Temur Tawnyback's paid as {2}")
        .interaction(&[names::HELM_OF_AWAKENING])
        .hand(P0, &[TAWNYBACK])
        .battlefield(P0, &[names::FOREST, names::ISLAND])
        .battlefield(P1, &[names::HELM_OF_AWAKENING, names::HELM_OF_AWAKENING])
        .actions(&[ME.casts(TAWNYBACK), Resolve, ME.controls(TAWNYBACK, 1)]),
];

/// The symbol counts two in the mana value (see CR 202.3f), "use the largest component of each
/// hybrid symbol", and makes its card the color (see CR 202.2d).
pub(super) const READ: &[Scenario] = &[
    Scenario::new("Temur Tawnyback has mana value six, enough for Despark")
        .interaction(&[names::DESPARK])
        .battlefield(P0, &[TAWNYBACK])
        .battlefield(P1, &[names::PLAINS, names::SWAMP])
        .hand(P1, &[names::DESPARK])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.passes(),
            THEM.casts(names::DESPARK),
            ME.has(Zone::Exile, TAWNYBACK, 1),
        ]),
    Scenario::new("Temur Tawnyback is blue, so Red Elemental Blast destroys it")
        .interaction(&[names::RED_ELEMENTAL_BLAST])
        .battlefield(P0, &[TAWNYBACK])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[names::RED_ELEMENTAL_BLAST])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.passes(),
            THEM.casts(names::RED_ELEMENTAL_BLAST),
            ME.has(Zone::Graveyard, TAWNYBACK, 1),
        ]),
];
