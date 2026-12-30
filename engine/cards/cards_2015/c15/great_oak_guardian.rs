// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Oak Guardian {5}{G}
//! Creature — Treefolk, 4/5
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Reach
//! When this creature enters, creatures target player controls get +2/+2 until end of turn. Untap
//! them.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Objects = permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::GreatOakGuardian
    .keywords(Keywords::FLASH.union(Keywords::REACH))
    .abilities(&[when_enters(&sequence(&[
        modify(THEIRS, &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        Effect::Untap(THEIRS),
    ]))
    .target(&TargetSpec::player())])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
