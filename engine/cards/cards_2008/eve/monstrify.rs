// Generated from the card store by `just card header`: notes go below the end marker.
//! Monstrify {3}{G}
//! Sorcery
//!
//! Target creature gets +4/+4 until end of turn.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (unread b3225ece8aa2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Monstrify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Retrace])
    .card();
