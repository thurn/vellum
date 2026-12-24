// Generated from the card store by `just card header`: notes go below the end marker.
//! Quasiduplicate {1}{U}{U}
//! Sorcery
//!
//! Create a token that's a copy of target creature you control.
//! Jump-start (You may cast this card from your graveyard by discarding a card in addition to
//! paying its other costs. Then exile this card.)
// End of the generated card header.
// Provisional (unread ce01e0338a0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Quasiduplicate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&create_copy(you(), target()))])
    .casting(&[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)])
    .card();
