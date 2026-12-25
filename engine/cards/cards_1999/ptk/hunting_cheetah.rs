// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunting Cheetah {2}{G}
//! Creature — Cat, 2/3
//!
//! Whenever this creature deals damage to an opponent, you may search your library for a Forest
//! card, reveal that card, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 97b5dbd0d437, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntingCheetah
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&may(
            you(),
            &search(you(), Filter::Subtype(Subtype::Forest), Found::RevealToHand),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
