// Generated from the card store by `just card header`: notes go below the end marker.
//! Starseer Mentor {3}{W}{B}
//! Creature — Bat Warlock, 3/5
//!
//! Flying, vigilance
//! At the beginning of your end step, if you gained or lost life this turn, target opponent loses 3
//! life unless they sacrifice a nonland permanent of their choice or discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(nonland())];
static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&DISCARD)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];
static LOSE: Effect = lose_life(target_player(), 3);

pub static CARD: CardDef = Printed::StarseerMentor
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Any(&[
                Condition::GainedLifeThisTurn(Players::You),
                Condition::LostLifeThisTurn(Players::You),
            ]))
            .target(&TargetSpec::opponent())
            .effect(&Effect::Unless {
                effect: &LOSE,
                player: target_player(),
                cost: Cost::of_parts(&EITHER_PART),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Starseer Mentor's opponent discards a card instead of losing life")
                .interaction(&[Card::AbandonHope, Card::AngelOfMercy])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::StarseerMentor,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[Card::AngelOfMercy])
                .library(P0, &[Card::Island; 20])
                .hand(P1, &[Card::AbandonHope])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::AngelOfMercy),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::choose(P1, DecisionKind::ChooseUpTo, Card::AbandonHope),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::Upkeep,
                    },
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::AbandonHope),
                        count: 1,
                    }),
                ]),
        ];
}
