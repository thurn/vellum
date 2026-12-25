// Generated from the card store by `just card header`: notes go below the end marker.
//! Survivor of the Unseen {2}{U}
//! Creature — Human Wizard, 2/1
//!
//! Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! {T}: Draw two cards, then put a card from your hand on top of your library.
// End of the generated card header.
// Provisional (unread fb90f76b26e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurvivorOfTheUnseen
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{2}"))),
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 2), put_back(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
