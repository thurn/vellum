// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Advantage {1}{W}
//! Instant
//!
//! Target player sacrifices an enchantment of their choice. Bolster 1. (Choose a creature with the
//! least toughness among creatures you control and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 787055599ca8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbzanAdvantage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), Filter::Types(Types::ENCHANTMENT), 1),
            bolster(1),
        ]))])
    .card();
