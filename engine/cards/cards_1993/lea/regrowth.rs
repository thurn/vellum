// Generated from the card store by `just card header`: notes go below the end marker.
//! Regrowth {1}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Regrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&return_to_hand(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Regrowth returns the Kenrith's Transformation that Beast Within destroyed, and ward asks again")
            .interaction(&[Card::BeastWithin, Card::KenrithsTransformation, Card::OwlinShieldmage])
            .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest])
    .hand(P0, &[Card::KenrithsTransformation, Card::BeastWithin, Card::Regrowth])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::OwlinShieldmage])
    .library(P1, &[Card::Island; 20])
    .actions(&[Action::cast(P0, Card::KenrithsTransformation),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, Card::BeastWithin),
        Action::choose(P0, DecisionKind::Target, Card::KenrithsTransformation),
        Action::cast(P0, Card::Regrowth),
        Action::choose(P0, DecisionKind::Target, Card::KenrithsTransformation),
        Action::cast(P0, Card::KenrithsTransformation),
        Action::choose(P0, DecisionKind::Target, Card::OwlinShieldmage),
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
        Action::assert(Assertion::Life { player: P0, life: 14 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(Card::BeastWithin), count: 1 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(Card::Regrowth), count: 1 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: None, count: 2 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Hand, card: None, count: 2 }),
    ]),
    ];
}
