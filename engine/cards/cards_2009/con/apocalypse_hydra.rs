// Generated from the card store by `just card header`: notes go below the end marker.
//! Apocalypse Hydra {X}{R}{G}
//! Creature — Hydra, 0/0
//!
//! This creature enters with X +1/+1 counters on it. If X is 5 or more, it enters with an
//! additional X +1/+1 counters on it.
//! {1}{R}, Remove a +1/+1 counter from this creature: It deals 1 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If X is 5 or more".
static FIVE_OR_MORE: Condition =
    Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(5));
static X_COUNTERS: Replacement =
    Replacement::enters_with_counters(CounterKind::PlusOne, &Amount::X);

pub static CARD: CardDef = Printed::ApocalypseHydra
    .abilities(&[
        Ability::replacing(&X_COUNTERS),
        Ability::replacing(&X_COUNTERS)
            .only_if(&FIVE_OR_MORE)
            .in_paragraph_before(),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Apocalypse Hydra put onto the battlefield by Beacon of Unrest has no counters and dies",
    )
    .interaction(&[Card::BeaconOfUnrest])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            Card::Forest,
            Card::Mountain,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
        ],
    )
    .hand(P0, &[Card::BeaconOfUnrest, Card::ApocalypseHydra])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::Island, Card::Island])
    .hand(P1, &[Card::Counterspell])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::ApocalypseHydra),
        Action::answer(P0, DecisionKind::X, Pick::Number { n: 3 }),
        Action::cast(P1, Card::Counterspell),
        Action::pass(P1),
        Action::pass(P1),
        Action::cast(P0, Card::BeaconOfUnrest),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::Counterspell),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Hand,
            card: Some(Card::BeaconOfUnrest),
            count: 0,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::ApocalypseHydra,
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::ApocalypseHydra),
            count: 1,
        }),
    ])];
}
