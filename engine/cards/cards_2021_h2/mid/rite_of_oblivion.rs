// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of Oblivion {W}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a nonland permanent.
//! Exile target nonland permanent.
//! Flashback {2}{W}{B} (You may cast this card from your graveyard for its flashback cost and any
//! additional costs. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiteOfOblivion
    .additional_cost(&[CostPart::sacrifice(nonland())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&exile(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{W}{B}"),
        parts: &[],
    }])
    .card();
