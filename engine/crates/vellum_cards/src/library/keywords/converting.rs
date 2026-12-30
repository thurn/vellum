//! More Than Meets the Eye ([CR 702.162a]), living metal ([CR 702.161a]) and converting
//! ([CR 701.28a]), and a trigger on a creature and a creature of a kind attacking together
//! ([CR 508.3a]).
//!
//! [CR 508.3a]: https://yawgatog.com/resources/magic-rules/#R5083a
//! [CR 701.28a]: https://yawgatog.com/resources/magic-rules/#R70128a
//! [CR 702.161a]: https://yawgatog.com/resources/magic-rules/#R702161a
//! [CR 702.162a]: https://yawgatog.com/resources/magic-rules/#R702162a

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const ALLY: &str = names::GOLDBUG_HUMANITYS_ALLY;
const SCOUT: &str = names::GOLDBUG_SCRAPPY_SCOUT;
const HUMAN: &str = names::GLORY_SEEKER;
const GIANT: &str = names::HILL_GIANT;
/// "Draw a card."
const DRAW: &str = names::REACH_THROUGH_MISTS;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;

/// Goldbug on the battlefield with its back face up.
const CONVERTED: Permanent = Permanent::new(ALLY).transformed();

/// Goldbug cast for its More Than Meets the Eye cost.
const CAST_CONVERTED: Action = Action::Cast {
    player: P0,
    card: ALLY,
    face: FaceIx::BACK,
    costs: Castings::only(0),
};

/// "You may cast this card converted by paying [cost] rather than its mana cost"
/// ([CR 702.162a]), from "any zone from which the spell may be cast", and "During your turn, this
/// permanent is an artifact creature in addition to its other types" ([CR 702.161a]).
///
/// [CR 702.161a]: https://yawgatog.com/resources/magic-rules/#R702161a
/// [CR 702.162a]: https://yawgatog.com/resources/magic-rules/#R702162a
const CASTS: &[Scenario] = &[
    Scenario::new("a card cast converted is a creature only on its controller's turns")
        .battlefield(P0, &[PLAINS, ISLAND])
        .hand(P0, &[ALLY])
        .actions(&[
            CAST_CONVERTED,
            Resolve,
            ME.controls(SCOUT, 1),
            ME.creature(SCOUT, true),
            ME.pt(SCOUT, 1, 3),
            advance_to(2, TurnStep::Upkeep),
            ME.creature(SCOUT, false),
            advance_to(3, TurnStep::Upkeep),
            ME.creature(SCOUT, true),
        ]),
    Scenario::new("a card is cast converted when both faces are affordable")
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND])
        .hand(P0, &[ALLY])
        .actions(&[CAST_CONVERTED, Resolve, ME.controls(SCOUT, 1)]),
    Scenario::new("a card is cast converted from a graveyard that it may be cast from")
        .interaction(&[names::MULDROTHA_THE_GRAVETIDE])
        .battlefield(P0, &[names::MULDROTHA_THE_GRAVETIDE, PLAINS, ISLAND])
        .graveyard(P0, &[ALLY])
        .actions(&[CAST_CONVERTED, Resolve, ME.controls(SCOUT, 1)]),
    // "Only one alternative cost can be applied to any one spell as it's being cast" (CR 118.9a),
    // so the offer is to cast the front face or nothing.
    Scenario::new("a card cast for the miracle it is given is not converted")
        .interaction(&[names::MOLECULE_MAN, names::THINK_TWICE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::MOLECULE_MAN, ISLAND, ISLAND])
        .hand(P0, &[names::THINK_TWICE])
        .library(P0, &[ALLY, PLAINS])
        .actions(&[
            ME.casts(names::THINK_TWICE),
            Resolve,
            ME.yes(),
            Resolve,
            ME.deciding(DecisionKind::CastOffer, 2),
            ME.chooses(DecisionKind::CastOffer, ALLY),
            Resolve,
            ME.controls(ALLY, 1),
        ]),
];

/// A Vehicle with living metal is a creature on the turn of whoever controls it now.
const CONTROL: &[Scenario] = &[Scenario::new(
    "a Vehicle with living metal becomes a creature as the active player takes control of it",
)
.interaction(&[names::HIJACK])
.battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
.hand(P0, &[names::HIJACK])
.permanents(P1, &[CONVERTED])
.actions(&[
    THEM.creature(SCOUT, false),
    ME.casts(names::HIJACK),
    Resolve,
    ME.controls(SCOUT, 1),
    ME.creature(SCOUT, true),
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(SCOUT),
    advance_to(1, TurnStep::EndOfCombat),
    THEM.life(19),
])];

/// "To convert a permanent, turn it so that its other face is up" ([CR 701.28a]). An ability
/// converts its own permanent only if that permanent "hasn't converted or transformed since the
/// ability was put onto the stack" ([CR 701.28f]), and one that can't transform "also can't
/// convert" ([CR 701.28g]).
///
/// [CR 701.28a]: https://yawgatog.com/resources/magic-rules/#R70128a
/// [CR 701.28f]: https://yawgatog.com/resources/magic-rules/#R70128f
/// [CR 701.28g]: https://yawgatog.com/resources/magic-rules/#R70128g
const CONVERTS: &[Scenario] = &[
    Scenario::new("two copies of an ability that converts its permanent convert it once")
        .interaction(&[DRAW, names::STRIONIC_RESONATOR])
        .battlefield(
            P0,
            &[
                ALLY,
                names::STRIONIC_RESONATOR,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .hand(P0, &[DRAW, DRAW])
        .library(P0, &[PLAINS; 6])
        .actions(&[
            ME.casts(DRAW),
            Resolve,
            ME.controls(ALLY, 1),
            ME.casts(DRAW),
            stack(2),
            ME.activates(names::STRIONIC_RESONATOR, 0),
            Resolve,
            Resolve,
            ME.controls(SCOUT, 1),
            Resolve,
            ME.controls(SCOUT, 1),
        ]),
    Scenario::new("a permanent that can't transform doesn't convert")
        .interaction(&[DRAW, names::BOUND_BY_MOONSILVER])
        .battlefield(P0, &[ALLY, ISLAND, ISLAND, ISLAND, PLAINS])
        .hand(P0, &[DRAW, names::BOUND_BY_MOONSILVER])
        .library(P0, &[PLAINS; 6])
        .actions(&[
            ME.casts(names::BOUND_BY_MOONSILVER),
            Resolve,
            ME.casts(DRAW),
            stack(2),
            Resolve,
            ME.controls(ALLY, 1),
        ]),
];

/// "An ability that reads 'Whenever [a creature] attacks, . . .' triggers if that creature is
/// declared as an attacker." ([CR 508.3a]) The Vehicle's ability asks for a Human too, and the
/// Vehicle itself is one if it is a Human.
///
/// [CR 508.3a]: https://yawgatog.com/resources/magic-rules/#R5083a
const ATTACKS: &[Scenario] = &[
    Scenario::new("a Vehicle attacks with a Human, converts and prevents the Human's damage")
        .interaction(&[HUMAN, GIANT])
        .permanents(P0, &[CONVERTED, Permanent::new(HUMAN)])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SCOUT),
            ME.attacks_with(HUMAN),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.controls(ALLY, 1),
            ME.passes(),
            Action::choose(P1, DecisionKind::Blocker, GIANT),
            Action::choose(P1, DecisionKind::BlockTarget, HUMAN),
            advance_to(1, TurnStep::EndOfCombat),
            ME.controls(HUMAN, 1),
            THEM.life(17),
        ]),
    Scenario::new("a Vehicle that attacks with no Human doesn't convert")
        .interaction(&[GIANT])
        .permanents(P0, &[CONVERTED, Permanent::new(GIANT)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SCOUT),
            ME.attacks_with(GIANT),
            stack(0),
            ME.controls(SCOUT, 1),
        ]),
    Scenario::new("a Vehicle that is itself a Human converts as it attacks alone")
        .interaction(&[names::MASKWOOD_NEXUS])
        .permanents(P0, &[CONVERTED, Permanent::new(names::MASKWOOD_NEXUS)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SCOUT),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.controls(ALLY, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ALLY, CASTS),
    (ALLY, CONTROL),
    (ALLY, CONVERTS),
    (ALLY, ATTACKS),
];
