// Generated from the card store by `just card header`: notes go below the end marker.
//! Soothsaying {U}
//! Enchantment
//!
//! {3}{U}{U}: Shuffle your library.
//! {X}: Look at the top X cards of your library, then put them back in any order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Soothsaying
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{U}{U}"))).effect(&shuffle(you())),
        Ability::activated(Cost::mana(mana("{X}"))).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::X,
            take: Taken::None,
            top: 0,
            top_optional: false,
            rest: LibraryRest::Top,
        }),
    ])
    .card();
