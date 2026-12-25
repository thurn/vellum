// Generated from the card store by `just card header`: notes go below the end marker.
//! First-Sphere Gargantua {4}{B}{B}
//! Creature — Phyrexian Horror, 5/4
//!
//! When this creature enters, you draw a card and you lose 1 life.
//! Unearth {2}{B} ({2}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread fd89a1a27845, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirstSphereGargantua
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::unearth(mana("{2}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
