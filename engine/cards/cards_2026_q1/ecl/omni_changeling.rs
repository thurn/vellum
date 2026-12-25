// Generated from the card store by `just card header`: notes go below the end marker.
//! Omni-Changeling {3}{U}{U}
//! Creature — Shapeshifter, 0/0
//!
//! Changeling (This card is every creature type.)
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! You may have this creature enter as a copy of any creature on the battlefield, except it has
//! changeling.
// End of the generated card header.
// Provisional (unread 638bd1579450, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OmniChangeling
    .keywords(Keywords::CHANGELING.union(Keywords::CONVOKE))
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::CREATURE),
        Some(ExceptIx::new(0)),
    ))])
    .excepts(&[CopyException(&[CopyChange::AddKeywords(
        Keywords::CHANGELING,
    )])])
    .card();
