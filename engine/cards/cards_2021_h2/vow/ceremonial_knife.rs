// Generated from the card store by `just card header`: notes go below the end marker.
//! Ceremonial Knife {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has "Whenever this creature deals combat damage, create a Blood
//! token." (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread a807ae2a5eb0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::CeremonialKnife
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE).effect(&create_tokens(you(), &BLOOD, 1)),
    ])
    .card()
    .creating(&[&BLOOD]);
