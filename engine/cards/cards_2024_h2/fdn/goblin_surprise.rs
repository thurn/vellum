// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Surprise {2}{R}
//! Instant
//!
//! Choose one —
//! • Creatures you control get +2/+0 until end of turn.
//! • Create two 1/1 red Goblin creature tokens.
// End of the generated card header.
// Phase draft e5635cd1275d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Goblin Surprise
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::GoblinSurprise
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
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
            ),
            Mode::new(&create_tokens(you(), &GOBLIN, 2), &[]),
        ],
        spree: false,
    })])
    .card()
    .creating(&[&GOBLIN]);
