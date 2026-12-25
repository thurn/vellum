// Generated from the card store by `just card header`: notes go below the end marker.
//! Stand United {1}{G/W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If it's an Ally, scry 2. (Look at the top two
//! cards of your library, then put any number of them on the bottom and the rest on top in any
//! order.)
// End of the generated card header.
// Provisional (unread 677021d4d1d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::StandUnited
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Subtype(Subtype::Ally),
                ),
                &scry(you(), 2),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
