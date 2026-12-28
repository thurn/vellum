// Generated from the card store by `just card header`: notes go below the end marker.
//! Information Dealer {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Look at the top X cards of your library, where X is the number of Wizards on the
//! battlefield, then put them back in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InformationDealer
    .abilities(&[Ability::activated(Cost::TAP)
        .where_x()
        .effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Count(&permanents(Filter::Subtype(Subtype::Wizard))),
            take: Taken::None,
            top: 0,
            top_optional: false,
            rest: LibraryRest::Top,
        })])
    .card();
