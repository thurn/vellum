// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Vantress {2}{U}{U}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, choose up to one other target enchantment or artifact. If
//! you're the monarch, you may create a token that's a copy of it. If you're not the monarch, you
//! may have this enchantment become a copy of it, except it has this ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MONARCH: Condition = Condition::Holds(Players::You, PlayerDesignation::Monarch);

/// "At the beginning of your upkeep, choose up to one other target enchantment or artifact ...".
/// The copy of this permanent keeps this ability, so the face also lists it in its grants.
const UPKEEP: Ability = Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
    .target(
        &TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT.union(Types::ARTIFACT)),
        )
        .other(),
    )
    .effect(&sequence(&[
        if_then(MONARCH, &may(you(), &create_copy(you(), target()))),
        if_then(
            Condition::Not(&MONARCH),
            &may(
                you(),
                &become_copy_except(this(), target(), ExceptIx::new(0)),
            ),
        ),
    ]));

pub static CARD: CardDef = Printed::CourtOfVantress
    .abilities(&[when_enters(&become_monarch(you())), UPKEEP])
    .grants(&[UPKEEP])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the monarch makes a token copy of an artifact")
            .interaction(&[Card::SolRing])
            .hand(P0, &[Card::CourtOfVantress])
            .battlefield(
                P0,
                &[
                    Card::SolRing,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::CourtOfVantress),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.target_count(1),
                Resolve,
                ME.yes(),
                ME.controls(Card::SolRing, 2),
                ME.controls(Card::CourtOfVantress, 1),
            ]),
        Scenario::new("without the crown the Court becomes a copy and copies again")
            .interaction(&[Card::SolRing, Card::GloriousAnthem])
            .battlefield(P0, &[Card::CourtOfVantress])
            .battlefield(P1, &[Card::SolRing, Card::GloriousAnthem])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.target_count(1),
                ME.targets(Card::SolRing),
                Resolve,
                ME.yes(),
                ME.controls(Card::SolRing, 1),
                ME.controls(Card::CourtOfVantress, 0),
                advance_to(4, TurnStep::End),
                THEM.passes(),
                ME.target_count(1),
                ME.targets(Card::GloriousAnthem),
                Resolve,
                ME.yes(),
                ME.controls(Card::GloriousAnthem, 1),
                ME.controls(Card::SolRing, 0),
            ]),
        Scenario::new("with nothing else to copy the Court asks nothing")
            .battlefield(P0, &[Card::CourtOfVantress])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.controls(Card::CourtOfVantress, 1),
            ]),
        Scenario::new("a target destroyed in response copies nothing")
            .interaction(&[Card::Disenchant, Card::SolRing])
            .hand(P0, &[Card::Disenchant])
            .battlefield(P0, &[Card::CourtOfVantress, Card::Plains, Card::Plains])
            .battlefield(P1, &[Card::SolRing])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.passes(),
                ME.target_count(1),
                ME.casts(Card::Disenchant),
                ME.targets(Card::SolRing),
                Resolve,
                Resolve,
                ME.controls(Card::CourtOfVantress, 1),
            ]),
    ];
}
