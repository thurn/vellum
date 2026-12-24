// Generated from the card store by `just card header`: notes go below the end marker.
//! Maximize Velocity {R}
//! Sorcery
//!
//! Target creature gets +1/+1 and gains haste until end of turn.
//! Jump-start (You may cast this card from your graveyard by discarding a card in addition to
//! paying its other costs. Then exile this card.)
// End of the generated card header.
// Provisional (unread d6bb93653655, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaximizeVelocity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)])
    .card();
