// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade Juggler {4}{B}
//! Creature — Human Rogue, 3/2
//!
//! Spectacle {2}{B} (You may cast this spell for its spectacle cost rather than its mana cost if an
//! opponent lost life this turn.)
//! When this creature enters, it deals 1 damage to you and you draw a card.
// End of the generated card header.
// Provisional (unread 42d26fd6f9ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladeJuggler
    .abilities(&[when_enters(&sequence(&[
        deal_damage_to(you(), 1),
        draw(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .casting(&[CastingOption::keyed(CostKeyword::Spectacle, mana("{2}{B}"))])
    .card();
