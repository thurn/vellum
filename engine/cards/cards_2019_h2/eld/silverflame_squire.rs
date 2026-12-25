// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverflame Squire {1}{W}
//! Creature — Human Soldier, 2/1
//!
//! On Alert {2}{W}
//! Instant — Adventure
//!
//! Target creature gets +2/+2 until end of turn. Untap it. (Then exile this card. You may cast the
//! creature later from exile.)
// End of the generated card header.
// Provisional (unread 6af6e435a225, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SilverflameSquire,
    PrintedShape::SilverflameSquire,
    &[
        Printed::SilverflameSquire,
        Printed::OnAlert
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    modify(
                        target(),
                        &[Modification::ModifyPt(2, 2)],
                        Duration::EndOfTurn,
                    ),
                    Effect::Untap(target()),
                ]))])
            .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])]),
    ],
);
