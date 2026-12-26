// Generated from the card store by `just card header`: notes go below the end marker.
//! Arms of Hadar {3}{B}
//! Sorcery
//!
//! Creatures target player controls get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread c17d8848a01f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmsOfHadar
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&modify(
            permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
