// Generated from the card store by `just card header`: notes go below the end marker.
//! This Town Ain't Big Enough {4}{U}
//! Instant
//!
//! This spell costs {3} less to cast if it targets a permanent you control.
//! Return up to two target nonland permanents to their owners' hands.
// End of the generated card header.
// Provisional (unread b74050b4e568, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThisTownAintBigEnough
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Whose(&Players::You),
                }),
                only: false,
            },
            SpellCost::Less(3),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOWN: &str = Card::ThisTownAintBigEnough;

    pub const SCENARIOS: &[Scenario] = &[
        // Two Islands pay for {1}{U}, the cost only with a permanent of the caster's as a target,
        // so no target at all is not one of the numbers offered.
        Scenario::new("two lands cast This Town Ain't Big Enough only at your own permanent")
            .battlefield(P0, &[Prop::Vanilla, Card::Island, Card::Island])
            .battlefield(P1, &[Prop::Flier, Prop::Artifact])
            .hand(P0, &[TOWN])
            .actions(&[
                ME.casts(TOWN),
                ME.deciding(DecisionKind::TargetCount, 2),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
                ME.targets(Prop::Flier),
                // Only the caster's own creature leaves the cost payable now, so nothing is asked.
                ME.tapped(Card::Island, 2),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.has(Zone::Hand, Prop::Flier, 1),
                THEM.controls(Prop::Artifact, 1),
            ]),
        Scenario::new(
            "two lands can't cast This Town Ain't Big Enough with no permanent to return",
        )
        .battlefield(P0, &[Card::Island, Card::Island])
        .battlefield(P1, &[Prop::Flier])
        .hand(P0, &[TOWN, Card::Plains])
        .actions(&[
            // Pass, or play the Plains.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    ];
}
