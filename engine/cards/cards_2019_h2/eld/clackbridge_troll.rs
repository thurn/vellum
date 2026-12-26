// Generated from the card store by `just card header`: notes go below the end marker.
//! Clackbridge Troll {3}{B}{B}
//! Creature — Troll, 8/8
//!
//! Trample, haste
//! When this creature enters, target opponent creates three 0/1 white Goat creature tokens.
//! At the beginning of combat on your turn, any opponent may sacrifice a creature of their choice.
//! If a player does, tap this creature, you gain 3 life, and you draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static GOAT: CardDef = Token::GoatToken.card();

pub static CARD: CardDef = Printed::ClackbridgeTroll
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&create_tokens(Players::Target(SpecIx::new(0)), &GOAT, 3)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                for_each_player(
                    Players::EachOpponent,
                    &may(
                        that_player(),
                        &sacrifice_chosen(that_player(), creature(), 1),
                    ),
                ),
                if_then(
                    Condition::Compare(
                        Amount::ThoseOf(Players::EachOpponent),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &sequence(&[Effect::Tap(this()), gain_life(you(), 3), draw(you(), 1)]),
                ),
            ]),
        ),
    ])
    .card()
    .creating(&[&GOAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
