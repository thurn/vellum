// Generated from the card store by `just card header`: notes go below the end marker.
//! Corroding Dragonstorm {1}{B}
//! Enchantment
//!
//! When this enchantment enters, each opponent loses 2 life and you gain 2 life. Surveil 2. (Look
//! at the top two cards of your library, then put any number of them into your graveyard and the
//! rest on top of your library in any order.)
//! When a Dragon you control enters, return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAGON_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()])),
);

pub static CARD: CardDef = Printed::CorrodingDragonstorm
    .abilities(&[
        when_enters(&sequence(&[
            lose_life(each_opponent(), 2),
            gain_life(you(), 2),
            surveil(you(), 2),
        ])),
        Ability::triggered(&DRAGON_ENTERS).effect(&return_to_hand(this())),
    ])
    .card();
