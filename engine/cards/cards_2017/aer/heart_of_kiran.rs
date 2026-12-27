// Generated from the card store by `just card header`: notes go below the end marker.
//! Heart of Kiran {2}
//! Legendary Artifact — Vehicle, 4/4
//!
//! Flying, vigilance
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
//! You may remove a loyalty counter from a planeswalker you control rather than pay Heart of
//! Kiran's crew cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartOfKiran
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::crew_or(&CostPart::OneOf(&[
        Cost::crew(3),
        Cost::part(&CostPart::remove_counter_from(
            CounterKind::Loyalty,
            Filter::Types(Types::PLANESWALKER),
        )),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VEHICLE: &str = Card::HeartOfKiran;
    const WALKER: &str = Prop::Planeswalker;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An opposing planeswalker cannot pay for crew")
            .battlefield(P0, &[VEHICLE, Prop::Vanilla])
            .hand(P0, &[Card::Island])
            .battlefield(P1, &[WALKER])
            .actions(&[ME.can_activate(VEHICLE, false), ME.creature(VEHICLE, false)]),
        Scenario::new("Choose loyalty twice without tapping the creature")
            .battlefield(P0, &[VEHICLE, WALKER, Prop::Flier])
            .actions(&[
                ME.activates(VEHICLE, 0),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.has_loyalty(WALKER, 2),
                ME.creature(VEHICLE, false),
                Resolve,
                ME.pt(VEHICLE, 4, 4),
                ME.activates(VEHICLE, 0),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.has_loyalty(WALKER, 1),
                ME.tapped(Prop::Flier, 0),
                ME.tapped(VEHICLE, 0),
            ]),
        Scenario::new("Choose the normal crew cost and keep all loyalty")
            .battlefield(P0, &[VEHICLE, WALKER, Prop::Flier])
            .actions(&[
                ME.activates(VEHICLE, 0),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.tapped(Prop::Flier, 1),
                ME.has_loyalty(WALKER, 3),
                Resolve,
                ME.creature(VEHICLE, true),
            ]),
    ];
}
