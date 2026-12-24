// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Slide {X}{2}{R}{R}
//! Sorcery
//!
//! All creatures get +X/-X until end of turn.
// End of the generated card header.
// Provisional (unread 8ba0ade85b37, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneSlide
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::pt_by(
            &Amount::X,
            &Amount::X,
            PtSigns::PlusMinus,
        )],
        Duration::EndOfTurn,
    ))])
    .card();
