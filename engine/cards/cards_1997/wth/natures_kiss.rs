// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Kiss {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! {1}, Exile the top card of your graveyard: Enchanted creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesKiss
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::exile_top_of_graveyard(Filter::Any)],
        ))
        .effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
