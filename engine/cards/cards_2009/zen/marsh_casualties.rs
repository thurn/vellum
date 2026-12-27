// Generated from the card store by `just card header`: notes go below the end marker.
//! Marsh Casualties {B}{B}
//! Sorcery
//!
//! Kicker {3} (You may pay an additional {3} as you cast this spell.)
//! Creatures target player controls get -1/-1 until end of turn. If this spell was kicked, those
//! creatures get -2/-2 until end of turn instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const CREATURES: Objects =
    permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::MarshCasualties
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &modify(
                CREATURES,
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            &modify(
                CREATURES,
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
