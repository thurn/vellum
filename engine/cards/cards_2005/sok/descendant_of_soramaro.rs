// Generated from the card store by `just card header`: notes go below the end marker.
//! Descendant of Soramaro {3}{U}
//! Creature — Human Wizard, 2/3
//!
//! {1}{U}: Look at the top X cards of your library, where X is the number of cards in your hand,
//! then put them back in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DescendantOfSoramaro
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .where_x()
        .effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Count(&hand_of(&Players::You)),
            take: Taken::None,
            top: 0,
            top_optional: false,
            rest: LibraryRest::Top,
        })])
    .card();
