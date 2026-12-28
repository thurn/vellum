// Generated from the card store by `just card header`: notes go below the end marker.
//! Northampton Farm
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Exile target creature you own.
//! {2}, {T}, Sacrifice this land: Return a creature card exiled with this land to the battlefield
//! under your control. Return each other card exiled with this land to its owner's hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NorthamptonFarm
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Owned(&Players::You)]),
            ))
            .effect(&exile_linked(target())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                choose(
                    you(),
                    matching(&exiled_with_this(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
                return_to_hand(exiled_with_this()),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FARM: &str = Card::NorthamptonFarm;
    const FIRST: &str = Prop::Vanilla;
    const SECOND: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Each Northampton Farm returns only the card it exiled")
            .battlefield(
                P0,
                &[
                    FARM,
                    FARM,
                    FIRST,
                    SECOND,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, &[Card::Plains; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.activates(FARM, 1),
                ME.targets(FIRST),
                Resolve,
                ME.activates(FARM, 1),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(FARM, 2),
                Resolve,
                ME.controls(FIRST, 1),
                ME.has(Zone::Exile, SECOND, 1),
            ]),
        Scenario::new("Northampton Farm returns one creature and hands back the other")
            .battlefield(
                P0,
                &[
                    FARM,
                    FIRST,
                    SECOND,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, &[Card::Plains; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.activates(FARM, 1),
                ME.targets(FIRST),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(FARM, 1),
                Resolve,
                advance_to(5, TurnStep::PrecombatMain),
                ME.activates(FARM, 2),
                Resolve,
                ME.picks(SECOND),
                ME.controls(SECOND, 1),
                ME.has(Zone::Hand, FIRST, 1),
            ]),
    ];
}
