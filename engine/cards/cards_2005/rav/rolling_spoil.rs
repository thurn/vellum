// Generated from the card store by `just card header`: notes go below the end marker.
//! Rolling Spoil {2}{G}{G}
//! Sorcery
//!
//! Destroy target land. If {B} was spent to cast this spell, all creatures get -1/-1 until end of
//! turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RollingSpoil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::SpentMana(mana("{B}")),
                &modify(
                    permanents(Filter::Types(Types::CREATURE)),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
