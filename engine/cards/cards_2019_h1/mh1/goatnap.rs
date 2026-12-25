// Generated from the card store by `just card header`: notes go below the end marker.
//! Goatnap {2}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. If that creature is a Goat, it also gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread b0a66ced79e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Goatnap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Subtype(Subtype::Goat),
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(3, 0)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
