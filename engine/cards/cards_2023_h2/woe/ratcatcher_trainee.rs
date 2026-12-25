// Generated from the card store by `just card header`: notes go below the end marker.
//! Ratcatcher Trainee {1}{R}
//! Creature — Human Peasant, 2/1
//!
//! During your turn, this creature has first strike.
//!
//! Pest Problem {2}{R}
//! Instant — Adventure
//!
//! Create two 1/1 black Rat creature tokens with "This token can't block." (Then exile this card.
//! You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread d54bf90f5019, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ratcatcher Trainee // Pest Problem
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = card_with_shape(
    Card::RatcatcherTrainee,
    PrintedShape::RatcatcherTrainee,
    &[
        Printed::RatcatcherTrainee.abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        })]),
        Printed::PestProblem.abilities(&[Ability::spell().effect(&create_tokens(you(), &RAT, 2))]),
    ],
)
.creating(&[&RAT]);
