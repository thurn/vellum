// Generated from the card store by `just card header`: notes go below the end marker.
//! Not of This World {7}
//! Kindred Instant — Eldrazi
//!
//! Counter target spell or ability that targets a permanent you control.
//! This spell costs {7} less to cast if it targets a spell or ability that targets a creature you
//! control with power 7 or greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_PERMANENTS: Recipients =
    Recipients::Permanents(permanents(Filter::Whose(&Players::You)));
static YOUR_GIANTS: Recipients = Recipients::Permanents(permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    power_at_least(7),
])));

pub static CARD: CardDef = Printed::NotOfThisWorld
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec {
                filter: Filter::Targets {
                    what: &YOUR_PERMANENTS,
                    only: false,
                },
                ..TargetSpec::spell_or_ability()
            })
            .effect(&counter(target())),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Stack,
                    filter: Filter::Targets {
                        what: &YOUR_GIANTS,
                        only: false,
                    },
                }),
                only: false,
            },
            SpellCost::Less(7),
        ))
        .on_the_stack(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Not of This World is free against an ability that targets your creature with power 7",
    )
    .interaction(&[Card::ProdigalSorcerer, Card::UlamogsCrusher])
    .at(2, P1, TurnStep::PrecombatMain)
    .hand(P0, &[Card::NotOfThisWorld])
    .battlefield(P0, &[Card::UlamogsCrusher])
    .battlefield(P1, &[Card::ProdigalSorcerer])
    .actions(&[
        THEM.activates(Card::ProdigalSorcerer, 0),
        THEM.targets(Card::UlamogsCrusher),
        ME.casts(Card::NotOfThisWorld),
        ME.has(Zone::Graveyard, Card::NotOfThisWorld, 1),
        stack(0),
        THEM.tapped(Card::ProdigalSorcerer, 1),
        ME.life(20),
    ])];
}
