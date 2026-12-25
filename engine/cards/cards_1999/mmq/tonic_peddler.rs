// Generated from the card store by `just card header`: notes go below the end marker.
//! Tonic Peddler {1}{W}
//! Creature — Human Spellshaper, 1/1
//!
//! {W}, {T}, Discard a card: Target player gains 3 life.
// End of the generated card header.
// Provisional (unread f72824fa3b0e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TonicPeddler
    .abilities(&[Ability::activated(Cost::of(
        mana("{W}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::player())
    .effect(&gain_life(target_player(), 3))])
    .card();
