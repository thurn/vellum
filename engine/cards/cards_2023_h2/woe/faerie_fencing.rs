// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Fencing {X}{B}
//! Instant
//!
//! Target creature gets -X/-X until end of turn. That creature gets an additional -3/-3 until end
//! of turn if you controlled a Faerie as you cast this spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A Faerie that you control.
const A_FAERIE: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Faerie),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::FaerieFencing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::AsCast(&exists(&permanents(A_FAERIE))),
                &modify(
                    target(),
                    &[Modification::ModifyPt(-3, -3)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
