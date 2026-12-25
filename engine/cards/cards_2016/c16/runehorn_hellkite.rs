// Generated from the card store by `just card header`: notes go below the end marker.
//! Runehorn Hellkite {5}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! {5}{R}, Exile this card from your graveyard: Each player discards their hand, then draws seven
//! cards.
// End of the generated card header.
// Provisional (unread 93cba11e08aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunehornHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{5}{R}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&sequence(&[
        discard_cards(hand_of(&each_player())),
        draw(each_player(), 7),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
