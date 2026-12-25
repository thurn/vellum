// Generated from the card store by `just card header`: notes go below the end marker.
//! Trustworthy Scout {1}{W}
//! Creature — Human Scout, 2/2
//!
//! {1}{W}, Exile this card from your graveyard: Search your library for a card named Trustworthy
//! Scout, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread d12d24fd53c3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrustworthyScout
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{W}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&search(
        you(),
        Filter::Named("Trustworthy Scout"),
        Found::RevealToHand,
    ))])
    .card();
