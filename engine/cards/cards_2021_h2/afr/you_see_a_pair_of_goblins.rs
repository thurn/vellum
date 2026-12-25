// Generated from the card store by `just card header`: notes go below the end marker.
//! You See a Pair of Goblins {2}{R}
//! Instant
//!
//! Choose one —
//! • Charge Them — Creatures you control get +2/+0 until end of turn.
//! • Befriend Them — Create two 1/1 red Goblin creature tokens.
// End of the generated card header.
// Provisional (unread 773466c4b0c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: You See a Pair of Goblins
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::YouSeeAPairOfGoblins
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            &[],
        )
        .costed(ManaCost::NONE, Some("Charge Them")),
        Mode::new(&create_tokens(you(), &GOBLIN, 2), &[])
            .costed(ManaCost::NONE, Some("Befriend Them")),
    ]))])
    .card()
    .creating(&[&GOBLIN]);
