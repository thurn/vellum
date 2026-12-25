// Generated from the card store by `just card header`: notes go below the end marker.
//! Founding of Omashu {2}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create two 1/1 white Ally creature tokens.
//! II — You may discard a card. If you do, draw a card.
//! III — Creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread f713279c0c8b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Founding of Omashu
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::FoundingOfOmashu
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &ALLY, 2)),
        Ability::chapter(2).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::chapter(3).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&ALLY]);
