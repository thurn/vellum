// Generated from the card store by `just card header`: notes go below the end marker.
//! History of Benalia {1}{W}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Create a 2/2 white Knight creature token with vigilance.
//! III — Knights you control get +2/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 568dc3934007, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: History of Benalia
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::HistoryOfBenalia
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&create_tokens(you(), &KNIGHT, 1)),
        Ability::chapter(3).effect(&modify(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Knight),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&KNIGHT]);
