// Generated from the card store by `just card header`: notes go below the end marker.
//! Narcissism {2}{G}
//! Enchantment
//!
//! {G}, Discard a card: Target creature gets +2/+2 until end of turn.
//! {G}, Sacrifice this enchantment: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread b306feff7ecc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Narcissism
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::discard(Filter::Any)]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
