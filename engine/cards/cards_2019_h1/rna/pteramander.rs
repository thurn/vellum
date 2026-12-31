// Generated from the card store by `just card header`: notes go below the end marker.
//! Pteramander {U}
//! Creature — Salamander Drake, 1/1
//!
//! Flying
//! {7}{U}: Adapt 4. This ability costs {1} less to activate for each instant and sorcery card in
//! your graveyard. (If this creature has no +1/+1 counters on it, put four +1/+1 counters on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pteramander
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{7}{U}")))
        .costs_less_by(&Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        )))
        .effect(&Effect::Adapt(4))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Pteramander adapts for less with instants in the graveyard")
                .interaction(&[Card::AncestralRecall])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Island, Card::Pteramander])
                .graveyard(
                    P0,
                    &[
                        Card::AncestralRecall,
                        Card::AncestralRecall,
                        Card::AncestralRecall,
                        Card::AncestralRecall,
                        Card::AncestralRecall,
                        Card::AncestralRecall,
                        Card::AncestralRecall,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::activate(P0, Card::Pteramander, 0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::Pteramander,
                        token: false,
                        power: 5,
                        toughness: 5,
                    }),
                ]),
        ];
}
