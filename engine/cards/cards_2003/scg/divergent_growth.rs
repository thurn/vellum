// Generated from the card store by `just card header`: notes go below the end marker.
//! Divergent Growth {G}
//! Instant
//!
//! Until end of turn, lands you control gain "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (unread d88e531cfb18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivergentGrowth
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
