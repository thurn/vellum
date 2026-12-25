// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's Onslaught {3}{R}
//! Instant
//!
//! Choose one —
//! • Create two 1/1 colorless Soldier artifact creature tokens.
//! • Creatures you control get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 2382e27242c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mishra's Onslaught
static SOLDIER: CardDef = Token::SoldierTokenC.card();

pub static CARD: CardDef = Printed::MishrasOnslaught
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&create_tokens(you(), &SOLDIER, 2), &[]),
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
    ]))])
    .card()
    .creating(&[&SOLDIER]);
