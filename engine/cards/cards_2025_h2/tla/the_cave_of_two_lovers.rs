// Generated from the card store by `just card header`: notes go below the end marker.
//! The Cave of Two Lovers {3}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create two 1/1 white Ally creature tokens.
//! II — Search your library for a Mountain or Cave card, reveal it, put it into your hand, then
//! shuffle.
//! III — Earthbend 3. (Target land you control becomes a 0/0 creature with haste that's still a
//! land. Put three +1/+1 counters on it. When it dies or is exiled, return it to the battlefield
//! tapped.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::TheCaveOfTwoLovers
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &ALLY, 2)),
        Ability::chapter(2).effect(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Subtype(Subtype::Cave),
            ]),
            Found::RevealToHand,
        )),
        Ability::chapter(3)
            .target(&earthbend_target())
            .effect(&earthbend(target(), Amount::Fixed(3))),
    ])
    .card()
    .creating(&[&ALLY]);
