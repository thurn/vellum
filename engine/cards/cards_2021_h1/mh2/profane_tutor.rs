// Generated from the card store by `just card header`: notes go below the end marker.
//! Profane Tutor
//! Sorcery
//!
//! Suspend 2—{1}{B} (Rather than cast this card from your hand, pay {1}{B} and exile it with two
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
//! Search your library for a card, put that card into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread aaec47302ab4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProfaneTutor
    .abilities(&[
        Ability::suspend(2, mana("{1}{B}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::spell().effect(&search(you(), Filter::Any, Found::ToHand)),
    ])
    .card();
