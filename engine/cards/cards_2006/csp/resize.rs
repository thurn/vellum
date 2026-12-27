// Generated from the card store by `just card header`: notes go below the end marker.
//! Resize {1}{G}
//! Instant
//!
//! Target creature gets +3/+3 until end of turn.
//! Recover {1}{G} (When a creature is put into your graveyard from the battlefield, you may pay
//! {1}{G}. If you do, return this card from your graveyard to your hand. Otherwise, exile this
//! card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Resize
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            )),
        Ability::recover(Cost::mana(mana("{1}{G}"))),
    ])
    .card();
