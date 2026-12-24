// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojutai Interceptor {3}{U}
//! Creature — Bird Soldier, 3/1
//!
//! Flying
//! Megamorph {3}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread b5124a966b5a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OjutaiInterceptor
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{3}{U}")))])
    .card();
