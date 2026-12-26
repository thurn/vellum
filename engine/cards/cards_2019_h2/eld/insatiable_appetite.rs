// Generated from the card store by `just card header`: notes go below the end marker.
//! Insatiable Appetite {1}{G}
//! Instant
//!
//! You may sacrifice a Food. If you do, target creature gets +5/+5 until end of turn. Otherwise,
//! that creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsatiableAppetite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Food))]),
            ),
            if_else(
                if_you_do(),
                &modify(
                    target(),
                    &[Modification::ModifyPt(5, 5)],
                    Duration::EndOfTurn,
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(3, 3)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
