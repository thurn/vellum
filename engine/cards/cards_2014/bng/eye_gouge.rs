// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye Gouge {B}
//! Instant
//!
//! Target creature gets -1/-1 until end of turn. If it's a Cyclops, destroy it.
// End of the generated card header.
// Provisional (unread 4470b3392338, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::EyeGouge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Subtype(Subtype::Cyclops),
                ),
                &destroy(target()),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
