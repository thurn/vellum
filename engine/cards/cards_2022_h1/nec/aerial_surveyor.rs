// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Surveyor {2}{W}
//! Artifact — Vehicle, 3/4
//!
//! Flying
//! Whenever this Vehicle attacks, if defending player controls more lands than you, search your
//! library for a basic Plains card, put it onto the battlefield tapped, then shuffle.
//! Crew 2
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialSurveyor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::DefendingPlayer),
                ]))),
                Comparison::MoreThan,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            ))
            .effect(&search(
                you(),
                Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            )),
        Ability::crew(2),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SURVEYOR: &str = Card::AerialSurveyor;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("as many lands as you is not more, so the attack triggers nothing")
            .battlefield(P0, &[SURVEYOR, Prop::GreenCreature, Card::Island])
            .battlefield(P1, &[Card::Island])
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                ME.activates(SURVEYOR, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SURVEYOR),
                stack(0),
            ]),
        Scenario::new("the search does nothing once the defending player has no more lands")
            .interaction(&[Card::StripMine])
            .battlefield(P0, &[SURVEYOR, Prop::GreenCreature])
            .battlefield(P1, &[Card::Island, Card::StripMine])
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                ME.activates(SURVEYOR, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(SURVEYOR),
                stack(1),
                THEM.activates(Card::StripMine, 1),
                THEM.targets(Card::Island),
                Resolve,
                ME.controls(Card::Plains, 0),
            ]),
    ];
}
