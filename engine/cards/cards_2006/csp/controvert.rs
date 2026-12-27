// Generated from the card store by `just card header`: notes go below the end marker.
//! Controvert {2}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Recover {2}{U}{U} (When a creature is put into your graveyard from the battlefield, you may pay
//! {2}{U}{U}. If you do, return this card from your graveyard to your hand. Otherwise, exile this
//! card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Controvert
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
        Ability::recover(Cost::mana(mana("{2}{U}{U}"))),
    ])
    .card();
