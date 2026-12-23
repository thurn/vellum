// Generated from the card store by `just card header`: notes go below the end marker.
//! Eldrazi Ravager {5}{C}
//! Creature — Eldrazi, 6/6
//!
//! Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their
//! choice.)
//! Sacrifice two Eldrazi: Return this card from your graveyard to your hand.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft de5ac58f7131: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EldraziRavager
    .abilities(&[
        Ability::annihilator(1),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Eldrazi),
            2,
        )]))
        .in_graveyard()
        .effect(&return_to_hand(this())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
