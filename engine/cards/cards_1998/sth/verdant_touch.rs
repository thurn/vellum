// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Touch {1}{G}
//! Sorcery
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Target land becomes a 2/2 creature that's still a land. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (unread d17583dc5a01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VerdantTouch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::AddTypes(Types::CREATURE),
            ],
            Duration::Indefinite,
        ))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();
