// Generated from the card store by `just card header`: notes go below the end marker.
//! Unchecked Growth {2}{G}
//! Instant — Arcane
//!
//! Target creature gets +4/+4 until end of turn. If it's a Spirit, it gains trample until end of
//! turn.
// End of the generated card header.
// Provisional (unread f7b8865dd858, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::UncheckedGrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(4, 4)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Subtype(Subtype::Spirit),
                ),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
