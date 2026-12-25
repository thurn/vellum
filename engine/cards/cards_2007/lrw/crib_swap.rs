// Generated from the card store by `just card header`: notes go below the end marker.
//! Crib Swap {2}{W}
//! Kindred Instant — Shapeshifter
//!
//! Changeling (This card is every creature type.)
//! Exile target creature. Its controller creates a 1/1 colorless Shapeshifter creature token with
//! changeling.
// End of the generated card header.
// Provisional (unread 115c72cfa2dd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Crib Swap
static SHAPESHIFTER: CardDef = Token::ShapeshifterToken
    .keywords(Keywords::CHANGELING)
    .card();

pub static CARD: CardDef = Printed::CribSwap
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            create_tokens(controller_of(nth_target(0)), &SHAPESHIFTER, 1),
        ]))])
    .card()
    .creating(&[&SHAPESHIFTER]);
