// Generated from the card store by `just card header`: notes go below the end marker.
//! Immortal Servitude {X}{W/B}{W/B}{W/B}
//! Sorcery
//!
//! Return each creature card with mana value X from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmortalServitude
    .abilities(&[Ability::spell().effect(&return_to_battlefield(cards_in(
        Zone::Graveyard,
        &you(),
        Filter::All(&[Filter::Types(Types::CREATURE), mana_value_is_x()]),
    )))])
    .card();
