// Generated from the card store by `just card header`: notes go below the end marker.
//! Vicious Betrayal {3}{B}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice any number of creatures.
//! Target creature gets +2/+2 until end of turn for each creature sacrificed this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWO_FOR_EACH: Amount =
    Amount::Times(2, &Amount::Count(&Objects::Paid(CostAction::Sacrifice)));

pub static CARD: CardDef = Printed::ViciousBetrayal
    .additional_cost(&[CostPart::sacrifice_any_number(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(&TWO_FOR_EACH, &TWO_FOR_EACH)],
            Duration::EndOfTurn,
        ))])
    .card();
