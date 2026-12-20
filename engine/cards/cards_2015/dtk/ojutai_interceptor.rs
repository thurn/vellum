// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojutai Interceptor {3}{U}
//! Creature — Bird Soldier, 3/1
//!
//! Flying
//! Megamorph {3}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft b5124a966b5a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OjutaiInterceptor
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{3}{U}")))])
    .card();
