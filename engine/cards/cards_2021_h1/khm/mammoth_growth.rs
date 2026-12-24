// Generated from the card store by `just card header`: notes go below the end marker.
//! Mammoth Growth {2}{G}
//! Instant
//!
//! Target creature gets +4/+4 until end of turn.
//! Foretell {G} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread 763d71279516, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MammothGrowth
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(4, 4)],
                Duration::EndOfTurn,
            )),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{G}"))])
    .card();
