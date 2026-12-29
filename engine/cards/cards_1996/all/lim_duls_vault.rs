// Generated from the card store by `just card header`: notes go below the end marker.
//! Lim-Dûl's Vault {U}{B}
//! Instant
//!
//! Look at the top five cards of your library. As many times as you choose, you may pay 1 life, put
//! those cards on the bottom of your library in any order, then look at the top five cards of your
//! library. Then shuffle and put the last cards you looked at this way on top in any order.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LimDulsVault
    .abilities(&[
        Ability::spell().effect(&Effect::Keyword(&KeywordEffect::LookAgainForLife {
            n: 5,
            life: 1,
        })),
    ])
    .card();
