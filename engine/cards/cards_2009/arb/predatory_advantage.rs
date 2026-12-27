// Generated from the card store by `just card header`: notes go below the end marker.
//! Predatory Advantage {3}{R}{G}
//! Enchantment
//!
//! At the beginning of each opponent's end step, if that player didn't cast a creature spell this
//! turn, create a 2/2 green Lizard creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LIZARD: CardDef = Token::LizardToken.card();

pub static CARD: CardDef = Printed::PredatoryAdvantage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachOpponent))
            .only_if(&Condition::Not(&Condition::CastSpellThisTurn(
                Players::ThatPlayer,
                &Filter::Types(Types::CREATURE),
            )))
            .effect(&create_tokens(you(), &LIZARD, 1)),
    ])
    .card()
    .creating(&[&LIZARD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ADVANTAGE: &str = Card::PredatoryAdvantage;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A countered creature spell was still cast, so no Lizard is made")
                .battlefield(P0, &[ADVANTAGE, Card::Island, Card::Island])
                .hand(P0, &[Prop::Instant])
                .battlefield(P1, &[Card::Forest, Card::Forest])
                .hand(P1, &[Prop::GreenCreature])
                .library(P0, &[Card::Island, Card::Island])
                .library(P1, &[Card::Island, Card::Island])
                .actions(&[
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(Prop::GreenCreature),
                    ME.casts(Prop::Instant),
                    advance_to(3, TurnStep::Upkeep),
                    THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                    ME.controls(Token::LizardToken.name, 0),
                ]),
        ];
}
