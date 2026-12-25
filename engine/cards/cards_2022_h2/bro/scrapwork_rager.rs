// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrapwork Rager {4}
//! Artifact Creature — Phyrexian Horror, 2/2
//!
//! When this creature enters, you draw a card and you lose 1 life.
//! Unearth {3}{B} ({3}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread 8e3f5d07b1ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrapworkRager
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::unearth(mana("{3}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
