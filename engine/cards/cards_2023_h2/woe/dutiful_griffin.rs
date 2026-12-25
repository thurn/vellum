// Generated from the card store by `just card header`: notes go below the end marker.
//! Dutiful Griffin {3}{W}{W}
//! Creature — Griffin, 4/4
//!
//! Flying
//! {2}{W}, Sacrifice two enchantments: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 1e8d17bb239d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DutifulGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{W}"),
        &[CostPart::sacrifice_n(Filter::Types(Types::ENCHANTMENT), 2)],
    ))
    .in_graveyard()
    .effect(&return_to_hand(this()))])
    .card();
