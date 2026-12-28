// Generated from the card store by `just card header`: notes go below the end marker.
//! Crippling Fatigue {1}{B}{B}
//! Sorcery
//!
//! Target creature gets -2/-2 until end of turn.
//! Flashback—{1}{B}, Pay 3 life. (You may cast this card from your graveyard for its flashback
//! cost. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CripplingFatigue
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{B}"),
        parts: &[CostPart::Life(3)],
    }])
    .card();
