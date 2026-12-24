// Generated from the card store by `just card header`: notes go below the end marker.
//! Roar of Endless Song {2}{G}{U}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Create a 5/5 green Elephant creature token.
//! III — Double the power and toughness of each creature you control until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEPHANT: CardDef = Token::ElephantTokenG55.card();

pub static CARD: CardDef = Printed::RoarOfEndlessSong
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&create_tokens(you(), &ELEPHANT, 1)),
        Ability::chapter(3).effect(&modify(
            permanents(Filter::All(&[creature(), yours()])),
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: true,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&ELEPHANT]);
