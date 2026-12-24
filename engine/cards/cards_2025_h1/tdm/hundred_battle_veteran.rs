// Generated from the card store by `just card header`: notes go below the end marker.
//! Hundred-Battle Veteran {3}{B}
//! Creature — Zombie Warrior, 4/2
//!
//! As long as there are three or more different kinds of counters among creatures you control, this
//! creature gets +2/+4.
//! You may cast this card from your graveyard. If you do, it enters with a finality counter on it.
//! (If a creature with a finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HundredBattleVeteran
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Distinct(Quality::CounterKind, &permanents(creature_you_control())),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        modifications: &[Modification::ModifyPt(2, 4)],
    })])
    .casting(&[CastingOption::FromGraveyard {
        only_if: None,
        parts: &[],
        enters_with: Some(CounterKind::Finality),
    }])
    .card();
