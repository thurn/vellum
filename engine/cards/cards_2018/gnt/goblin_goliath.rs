// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Goliath {4}{R}{R}
//! Creature — Goblin Mutant, 5/4
//!
//! When this creature enters, create a number of 1/1 red Goblin creature tokens equal to the number
//! of opponents you have.
//! {3}{R}, {T}: If a source you control would deal damage to an opponent this turn, it deals double
//! that damage to that player instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Rewrite;

// Token printings as made by: Goblin Goliath
static GOBLIN: CardDef = Token::GoblinToken.card();

static DOUBLE_TO_OPPONENTS: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::You),
    to: Some(Recipients::Players(Players::EachOpponent)),
    combat: None,
};

pub static CARD: CardDef = Printed::GoblinGoliath
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &GOBLIN,
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Arrival::NONE,
        )),
        Ability::activated(Cost::of(mana("{3}{R}"), &[CostPart::This(CostAction::Tap)])).effect(
            &Effect::ReplaceDamage {
                matching: &DOUBLE_TO_OPPONENTS,
                rewrite: Rewrite::Multiply(2),
                duration: Duration::EndOfTurn,
            },
        ),
    ])
    .card()
    .creating(&[&GOBLIN]);
