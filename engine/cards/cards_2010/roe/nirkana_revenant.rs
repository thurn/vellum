// Generated from the card store by `just card header`: notes go below the end marker.
//! Nirkana Revenant {4}{B}{B}
//! Creature — Vampire Shade, 4/4
//!
//! Whenever you tap a Swamp for mana, add an additional {B}.
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 999555b9fc42, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NirkanaRevenant
    .abilities(&[
        Ability::mana_change(&ManaChange::adds(
            Tapped::Your(Filter::Subtype(Subtype::Swamp)),
            Added::Of(ManaSet::one(ManaColor::Black)),
        )),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
