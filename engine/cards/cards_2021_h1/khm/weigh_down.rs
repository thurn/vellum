// Generated from the card store by `just card header`: notes go below the end marker.
//! Weigh Down {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, exile a creature card from your graveyard.
//! Target creature gets -3/-3 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeighDown
    .additional_cost(&[CostPart::exile(1, Zone::Graveyard, creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ))])
    .card();
