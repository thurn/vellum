//! Attack triggers that count the creatures declared as attackers: battalion, on Boros Elite,
//! and "whenever you attack with three or more creatures", on Armasaur Guide.

use vellum_card::CounterKind;
use vellum_engine::TurnStep;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, advance_to, stack};

use crate::names;

/// A 1/1 with battalion: +2/+2 until end of turn.
pub const ELITE: &str = names::BOROS_ELITE;
/// A 4/4 with vigilance that puts a +1/+1 counter on a creature when its controller attacks
/// with three or more creatures.
pub const GUIDE: &str = names::ARMASAUR_GUIDE;
/// A 2/2 with no abilities, to attack beside them.
const BEARS: &str = names::BALDUVIAN_BEARS;

/// Boros Elite attacks with two Balduvian Bears, so it and at least two other creatures attack
/// and battalion makes it a 3/3 until end of turn; with three Bears it is "at least" two others
/// too. Attacking with one Bears beside it, it stays a 1/1.
pub const BATTALION: &[Scenario] = &[
    Scenario::new("Battalion triggers when this creature and two others attack")
        .battlefield(P0, &[ELITE, BEARS, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELITE),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            ME.pt(ELITE, 3, 3),
            advance_to(2, TurnStep::Upkeep),
            ME.pt(ELITE, 1, 1),
        ]),
    Scenario::new("Battalion triggers when this creature and three others attack")
        .battlefield(P0, &[ELITE, BEARS, BEARS, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELITE),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            ME.pt(ELITE, 3, 3),
        ]),
    Scenario::new("Battalion does not trigger when this creature and one other attack")
        .battlefield(P0, &[ELITE, BEARS, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELITE),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(0),
            ME.pt(ELITE, 1, 1),
        ]),
];

/// Armasaur Guide attacks with two Balduvian Bears, three creatures, and puts a +1/+1 counter on
/// itself, and with three Bears, four creatures, it does too; with one Bears beside it, two
/// creatures, nothing triggers.
pub const ATTACK_WITH: &[Scenario] = &[
    Scenario::new("Attacking with three creatures triggers Armasaur Guide")
        .battlefield(P0, &[GUIDE, BEARS, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GUIDE),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            ME.targets(GUIDE),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            ME.counters(GUIDE, CounterKind::PlusOne, 1),
            ME.pt(GUIDE, 5, 5),
        ]),
    Scenario::new("Attacking with four creatures triggers Armasaur Guide")
        .battlefield(P0, &[GUIDE, BEARS, BEARS, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GUIDE),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            ME.targets(GUIDE),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            ME.counters(GUIDE, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Attacking with two creatures does not trigger Armasaur Guide")
        .battlefield(P0, &[GUIDE, BEARS, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GUIDE),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(0),
            ME.counters(GUIDE, CounterKind::PlusOne, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::BOROS_ELITE, BATTALION),
    (names::ARMASAUR_GUIDE, ATTACK_WITH),
];
