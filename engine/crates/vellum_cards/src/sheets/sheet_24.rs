//! Sticker sheet 24, "Familiar Beeble Mascot".
//!
//! {TK}{TK} — Whenever this creature attacks, untap target permanent.
//! {TK}{TK}{TK}{TK} — Whenever a creature enters under your control, creatures you control get
//! +1/+1 until end of turn.

use super::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&Effect::Untap(target()))],
    &[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
    ))
    .effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))],
);
