// Generated from the card store by `just card header`: notes go below the end marker.
//! Devout Chaplain {2}{W}
//! Creature — Human Cleric, 2/2
//!
//! {T}, Tap two untapped Humans you control: Exile target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 6254079b9622, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::DevoutChaplain
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Human),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(2),
            },
        ),
    ]))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]),
    ))
    .effect(&exile(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Sigarda stops an opponent's effects from making its controller sacrifice",
    )
    .interaction(&[
        Card::SigardaHostOfHerons,
        Card::CorpseTraders,
        Card::DiabolicEdict,
        Card::SheoldredWhisperingOne,
    ])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            Card::SigardaHostOfHerons,
            Card::DevoutChaplain,
            Card::CorpseTraders,
            Card::Swamp,
            Card::Swamp,
        ],
    )
    .hand(P0, &[Card::DiabolicEdict])
    .library(P0, &[Card::Island; 20])
    .battlefield(
        P1,
        &[Card::Swamp, Card::Swamp, Card::SheoldredWhisperingOne],
    )
    .hand(P1, &[Card::DiabolicEdict])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P1),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::cast(P1, Card::DiabolicEdict),
        Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P0),
        Action::answer(P1, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, Card::DiabolicEdict),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Life {
            player: P0,
            life: 20,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 20,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::SigardaHostOfHerons,
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::DevoutChaplain,
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::CorpseTraders,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::DiabolicEdict),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: None,
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: Card::SheoldredWhisperingOne,
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: Some(Card::DiabolicEdict),
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::SheoldredWhisperingOne),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::DiabolicEdict),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: None,
            count: 2,
        }),
    ])];
}
