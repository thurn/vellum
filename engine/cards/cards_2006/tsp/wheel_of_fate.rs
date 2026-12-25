// Generated from the card store by `just card header`: notes go below the end marker.
//! Wheel of Fate
//! Sorcery
//!
//! Suspend 4—{1}{R} (Rather than cast this card from your hand, pay {1}{R} and exile it with four
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
//! Each player discards their hand, then draws seven cards.
// End of the generated card header.
// Provisional (unread c0e1698436b2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WheelOfFate
    .abilities(&[
        Ability::suspend(4, mana("{1}{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::spell()
            .joined(&[vellum_card::Join::Then])
            .effect(&sequence(&[
                discard_cards(hand_of(&each_player())),
                draw(each_player(), 7),
            ])),
    ])
    .card();
