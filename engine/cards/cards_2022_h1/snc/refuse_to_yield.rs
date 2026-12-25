// Generated from the card store by `just card header`: notes go below the end marker.
//! Refuse to Yield {1}{W}
//! Instant
//!
//! Target creature gets +2/+7 until end of turn. Untap it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RefuseToYield
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 7)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
