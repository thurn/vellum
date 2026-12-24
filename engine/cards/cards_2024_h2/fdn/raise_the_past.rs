// Generated from the card store by `just card header`: notes go below the end marker.
//! Raise the Past {2}{W}{W}
//! Sorcery
//!
//! Return all creature cards with mana value 2 or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaiseThePast
    .abilities(&[Ability::spell().effect(&return_to_battlefield(cards_in(
        Zone::Graveyard,
        &you(),
        Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(2)]),
    )))])
    .card();
