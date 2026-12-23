//! An effect that lasts while a land has a counter, which takes the land's types and abilities,
//! and a triggered mana ability that asks which type of mana a tap produced: Ultima, Origin of
//! Oblivion.

use vellum_engine::card::{ManaColor, Subtype};
use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to};

use crate::{names, props};

const ULTIMA: &str = names::ULTIMA_ORIGIN_OF_OBLIVION;
const HEXMAGE: &str = names::VAMPIRE_HEXMAGE;
const URBORG: &str = names::URBORG_TOMB_OF_YAWGMOTH;
/// An artifact for {1}, so that how many are cast says how much mana was made.
const SCIMITAR: &str = props::EQUIPMENT.card;

/// Ultima attacks in the first turn, with its trigger on the stack.
const ATTACKS: [Action; 4] = [
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(ULTIMA),
    advance_to(1, TurnStep::DeclareAttackers),
];

/// "For as long as that land has a blight counter on it, it loses all land types and abilities"
/// ([CR 611.2b]): the effect ends with the counter, and a basic land that has no land type has
/// no mana ability of its own ([CR 305.6]), only the one the effect gives it. An ability in the
/// land's text still applies in layer 4, where Urborg makes each land a Swamp, before it is lost
/// in layer 6 ([CR 613.6]).
///
/// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
/// [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
/// [CR 613.6]: https://yawgatog.com/resources/magic-rules/#R6136
const WHILE_IT_HAS_THE_COUNTER: &[Scenario] = &[
    Scenario::new("a blighted Island is an Island again once its blight counter is removed")
        .interaction(&[HEXMAGE])
        .battlefield(P0, &[ULTIMA, HEXMAGE])
        .battlefield(P1, &[names::ISLAND])
        .actions(&[
            ATTACKS[0],
            ATTACKS[1],
            ATTACKS[2],
            ME.done_attacking(),
            Resolve,
            THEM.counters(names::ISLAND, CounterKind::Blight, 1),
            THEM.has_subtype(names::ISLAND, Subtype::Island, false),
            ME.activates(HEXMAGE, 0),
            ME.targets(names::ISLAND),
            Resolve,
            THEM.counters(names::ISLAND, CounterKind::Blight, 0),
            THEM.has_subtype(names::ISLAND, Subtype::Island, true),
        ]),
    Scenario::new("a blighted Forest taps for {C}, to which Ultima adds one")
        .battlefield(P0, &[ULTIMA, names::FOREST])
        .hand(P0, &[SCIMITAR; 2])
        .actions(&[
            ATTACKS[0],
            ATTACKS[1],
            ATTACKS[2],
            ATTACKS[3],
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(SCIMITAR),
            Resolve,
            ME.casts(SCIMITAR),
            Resolve,
            ME.controls(SCIMITAR, 2),
            ME.mana(ManaColor::Green, 0),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("a blighted Urborg still makes the other lands Swamps and is none itself")
        .interaction(&[URBORG])
        .battlefield(P0, &[ULTIMA])
        .battlefield(P1, &[URBORG, names::ISLAND])
        .actions(&[
            THEM.has_subtype(URBORG, Subtype::Swamp, true),
            ATTACKS[0],
            ATTACKS[1],
            ATTACKS[2],
            ME.targets(URBORG),
            Resolve,
            THEM.has_subtype(URBORG, Subtype::Swamp, false),
            THEM.has_subtype(names::ISLAND, Subtype::Swamp, true),
        ]),
];

/// "Whenever you tap a land for {C}, add an additional {C}": such an ability triggers when the
/// tap "produces mana or the specified type of mana" ([CR 106.12a]), so once for a land that
/// makes {C}{C}, never for one that makes a color, and for a land whose controller chooses the
/// type, only as they choose {C}. It "resolves immediately after the mana ability that triggered
/// it" ([CR 605.4a]), so the mana is there for the cost being paid.
///
/// [CR 106.12a]: https://yawgatog.com/resources/magic-rules/#R10612a
/// [CR 605.4a]: https://yawgatog.com/resources/magic-rules/#R6054a
const TAPPED_FOR_COLORLESS: &[Scenario] = &[
    Scenario::new("a land that makes {C}{C} makes one more, not two")
        .interaction(&[names::ANCIENT_TOMB])
        .battlefield(P0, &[ULTIMA, names::ANCIENT_TOMB])
        .hand(P0, &[SCIMITAR; 4])
        .actions(&[
            ME.casts(SCIMITAR),
            Resolve,
            ME.casts(SCIMITAR),
            Resolve,
            ME.casts(SCIMITAR),
            Resolve,
            ME.controls(SCIMITAR, 3),
            ME.has(Zone::Hand, SCIMITAR, 1),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("a land tapped for a color makes no {C}")
        .battlefield(P0, &[ULTIMA, names::ISLAND])
        .hand(P0, &[SCIMITAR])
        .actions(&[
            ME.casts(SCIMITAR),
            Resolve,
            ME.tapped(names::ISLAND, 1),
            ME.mana(ManaColor::Blue, 0),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("an opponent's land tapped for {C} makes no more")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ULTIMA])
        .battlefield(P1, &[names::WASTES])
        .hand(P1, &[SCIMITAR])
        .actions(&[
            THEM.casts(SCIMITAR),
            Resolve,
            THEM.tapped(names::WASTES, 1),
            THEM.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("a Reflecting Pool that could make {C} pays {2} by itself")
        .interaction(&[names::REFLECTING_POOL, names::BRONZE_SABLE])
        .battlefield(P0, &[ULTIMA, names::REFLECTING_POOL])
        .permanents(
            P0,
            &[vellum_scenario::Permanent::new(names::WASTES).tapped()],
        )
        .hand(P0, &[names::BRONZE_SABLE])
        .actions(&[
            ME.casts(names::BRONZE_SABLE),
            Resolve,
            ME.controls(names::BRONZE_SABLE, 1),
            ME.tapped(names::REFLECTING_POOL, 1),
            ME.mana(ManaColor::Colorless, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ULTIMA, WHILE_IT_HAS_THE_COUNTER),
    (ULTIMA, TAPPED_FOR_COLORLESS),
];
